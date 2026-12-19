//! The one lasting connection to each Codex socket: a WebSocket over the
//! Unix socket, opened on the first emission that needs it, `initialize`d
//! once and kept open. A thread stays loaded on Codex's server only while
//! some connection subscribes to it, so the connection that started a thread
//! is the one that must outlast it.
//!
//! Each request is written under a number of its own and waits for the answer
//! of that number for the Server's time at most: one that outlasts it is
//! unanswered, as the call may have been made. A thread of its own reads
//! every frame, hands each answer to its waiter, answers each ping, drops
//! every notification, and declines at once every request the server makes,
//! an approval among them, so no turn waits on an answer no one gives. When
//! the connection breaks, every waiter is told, and the next emission opens a
//! new one.
//!
//! No lock is held while a connection opens: one socket that hangs holds no
//! emission to another back. Opening is bounded by the Server's time too.
//!
//! Each thread Codex loaded for a connection, started or resumed on it, is
//! held by that connection until Codex lets it go. What a connection holds
//! is kept with its breaking: the read end of a pipe whose write end the
//! connection closes when it breaks, so a Follow of one of its threads can
//! wait on it beside the rollout.

use super::framing::{self, Received};
use crate::signal::Server;
use nexus::{Rejection, Unobserved};
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::io::{PipeReader, PipeWriter};
use std::os::unix::net::UnixStream;
use std::sync::mpsc::{channel, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError};
use std::time::Duration;

/// How a request of the server's is declined: JSON-RPC's code for a method
/// the client does not answer. Codex reads any error answer to an approval
/// as the approval denied.
const DECLINED: i64 = -32601;

/// How long a call to the Server may take: its Milliseconds.
fn time_of(server: &Server) -> Duration {
    super::duration(&server.milliseconds)
}

/// The time as a socket's timeout: a socket takes no zero one, and a time of
/// zero is still kept by the wait for the answer.
fn socket_timeout(time: Duration) -> Option<Duration> {
    Some(time).filter(|time| !time.is_zero())
}

/// Why a request had no answer to read.
#[derive(Debug, PartialEq, Eq)]
pub enum Failure {
    /// Codex refused the request, with this JSON-RPC error code.
    Refused(i64),
    /// No outcome was observed.
    Unobserved(Unobserved),
}

impl Failure {
    /// Nothing was done: the request never reached Codex.
    fn unadmitted() -> Self {
        Self::Unobserved(Unobserved::Rejected(Rejection::Unadmitted))
    }

    /// The request may have reached Codex.
    pub fn unanswered() -> Self {
        Self::Unobserved(Unobserved::Unanswered)
    }
}

type Reply = Result<Value, Failure>;

/// The requests waiting for their answers, by number.
struct Pending {
    waiting: HashMap<u64, Sender<Reply>>,
    last: u64,
    broken: bool,
}

/// One connection to one Server.
pub struct Connection {
    writer: Mutex<UnixStream>,
    pending: Mutex<Pending>,
    /// The write end of the pipe that tells the connection broke, closed
    /// when it breaks.
    unbroken: Mutex<Option<PipeWriter>>,
    /// The read end of that pipe: it hangs up when the connection breaks.
    breaking: Arc<PipeReader>,
}

/// What tells, for each thread a connection holds, that the connection
/// broke: by the thread's id.
fn holding() -> MutexGuard<'static, HashMap<String, Arc<PipeReader>>> {
    static HOLDING: OnceLock<Mutex<HashMap<String, Arc<PipeReader>>>> = OnceLock::new();
    locked(HOLDING.get_or_init(Default::default))
}

/// What Codex sends: an answer carries the number of its request, and its
/// result or its error; a notification carries a `method`; a request of the
/// server's carries both a `method` and an id of its own, which may be a
/// number or a string.
#[derive(Deserialize)]
struct Incoming {
    id: Option<Value>,
    method: Option<String>,
    #[serde(default)]
    result: Option<Value>,
    error: Option<Refusal>,
}

#[derive(Deserialize)]
struct Refusal {
    code: i64,
}

fn locked<Held>(mutex: &Mutex<Held>) -> MutexGuard<'_, Held> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Connection {
    /// The connection to the Server's socket, opened and initialized, and
    /// kept: the one that is open, or a new one when there is none. The
    /// connections are looked up under a lock that is not held while one
    /// opens.
    pub fn to(server: &Server) -> Result<Arc<Self>, Failure> {
        static OPEN: OnceLock<Mutex<HashMap<String, Arc<Connection>>>> = OnceLock::new();
        let open = OPEN.get_or_init(Default::default);
        let socket = &server.socket.0;
        let unbroken = |held: Option<&Arc<Connection>>| {
            held.filter(|held| !locked(&held.pending).broken)
                .map(Arc::clone)
        };
        if let Some(held) = unbroken(locked(open).get(socket)) {
            return Ok(held);
        }
        let connection = Self::opened(socket, time_of(server))?;
        let mut open = locked(open);
        // Another emission opened one meanwhile: that one is kept, and this
        // one, which holds no thread, is closed.
        if let Some(held) = unbroken(open.get(socket)) {
            connection.close();
            return Ok(held);
        }
        open.insert(socket.to_owned(), Arc::clone(&connection));
        Ok(connection)
    }

    /// A request made on the connection to the Server, and its answer read
    /// within the Server's time.
    pub fn request(server: &Server, method: &str, params: Value) -> Result<Value, Failure> {
        Self::to(server)?.call(method, params, time_of(server))
    }

    /// A request that loads a thread, made on the connection to the Server:
    /// where Codex answers it, the thread `loaded` reads from the answer is
    /// held by that connection from now.
    pub fn loading(
        server: &Server,
        method: &str,
        params: Value,
        loaded: impl FnOnce(&Value) -> Option<String>,
    ) -> Result<Value, Failure> {
        let connection = Self::to(server)?;
        let answer = connection.call(method, params, time_of(server))?;
        if let Some(thread) = loaded(&answer) {
            holding().insert(thread, Arc::clone(&connection.breaking));
        }
        Ok(answer)
    }

    /// A request that lets a thread go, made on the connection to the Server:
    /// where Codex answers it, no connection holds the thread any more.
    pub fn letting_go(
        server: &Server,
        method: &str,
        params: Value,
        thread: &str,
    ) -> Result<Value, Failure> {
        let answer = Self::request(server, method, params)?;
        holding().remove(thread);
        Ok(answer)
    }

    /// What hangs up when the connection that holds the thread breaks, where
    /// a connection holds it.
    pub fn holding(thread: &str) -> Option<Arc<PipeReader>> {
        holding().get(thread).cloned()
    }

    /// A connection to the socket, upgraded and initialized within the time:
    /// every read and write of the opening is bounded by it, and the
    /// connection's reader reads without a bound once it is open.
    fn opened(socket: &str, time: Duration) -> Result<Arc<Self>, Failure> {
        let mut stream = UnixStream::connect(socket).map_err(|_| Failure::unadmitted())?;
        stream
            .set_read_timeout(socket_timeout(time))
            .and_then(|()| stream.set_write_timeout(socket_timeout(time)))
            .map_err(|_| Failure::unadmitted())?;
        framing::send(&mut stream, framing::upgrade_request().as_bytes())
            .map_err(|_| Failure::unadmitted())?;
        if !framing::upgraded(&mut stream).map_err(|_| Failure::unadmitted())? {
            return Err(Failure::unadmitted());
        }
        stream
            .set_read_timeout(None)
            .map_err(|_| Failure::unadmitted())?;
        let reading = stream.try_clone().map_err(|_| Failure::unadmitted())?;
        let (breaking, unbroken) = std::io::pipe().map_err(|_| Failure::unadmitted())?;
        let connection = Arc::new(Self {
            writer: Mutex::new(stream),
            pending: Mutex::new(Pending {
                waiting: HashMap::new(),
                last: 0,
                broken: false,
            }),
            unbroken: Mutex::new(Some(unbroken)),
            breaking: Arc::new(breaking),
        });
        let reader = Arc::clone(&connection);
        std::thread::spawn(move || reader.read(reading));
        let initialized = connection
            .call(
                "initialize",
                json!({ "clientInfo": {
                    "name": "codex-harness-nexus",
                    "version": env!("CARGO_PKG_VERSION"),
                } }),
                time,
            )
            .and_then(|_| connection.notify("initialized"));
        // Opened but not initialized: the emission's own request was never
        // written, so nothing was done.
        if initialized.is_err() {
            connection.close();
            return Err(Failure::unadmitted());
        }
        Ok(connection)
    }

    /// The connection shut down: its reader ends, and tells every waiter.
    fn close(&self) {
        let _ = locked(&self.writer).shutdown(std::net::Shutdown::Both);
    }

    /// The request written under a number of its own, and its answer waited
    /// for within the time: one that outlasts it is unanswered.
    fn call(&self, method: &str, params: Value, time: Duration) -> Result<Value, Failure> {
        let (sender, receiver) = channel();
        let id = {
            let mut pending = locked(&self.pending);
            if pending.broken {
                return Err(Failure::unadmitted());
            }
            pending.last += 1;
            let id = pending.last;
            pending.waiting.insert(id, sender);
            id
        };
        let message = if params.is_null() {
            json!({ "id": id, "method": method })
        } else {
            json!({ "id": id, "method": method, "params": params })
        };
        if self.write(&message, id as u32, time).is_err() {
            locked(&self.pending).waiting.remove(&id);
            return Err(Failure::unanswered());
        }
        match receiver.recv_timeout(time) {
            Ok(reply) => reply,
            Err(RecvTimeoutError::Timeout) => {
                locked(&self.pending).waiting.remove(&id);
                Err(Failure::unanswered())
            }
            Err(RecvTimeoutError::Disconnected) => Err(Failure::unanswered()),
        }
    }

    /// A notification, which no answer follows.
    fn notify(&self, method: &str) -> Result<(), Failure> {
        self.write(&json!({ "method": method }), 0, Duration::ZERO)
            .map_err(|_| Failure::unanswered())
    }

    /// One message written whole, within the time where there is one: a
    /// socket that takes nothing for that long is not waited on.
    fn write(&self, message: &Value, mask: u32, time: Duration) -> std::io::Result<()> {
        let frame = framing::client_text(&message.to_string(), mask.to_be_bytes());
        let mut writer = locked(&self.writer);
        if let Some(timeout) = socket_timeout(time) {
            writer.set_write_timeout(Some(timeout))?;
        }
        framing::send(&mut *writer, &frame)
    }

    /// Reads every frame of the connection until it ends, then tells every
    /// waiter that it did.
    fn read(&self, mut stream: UnixStream) {
        loop {
            match framing::receive(&mut stream) {
                Ok(Received::Text(text)) => self.answered(&text),
                Ok(Received::Ping(payload)) => {
                    let pong = framing::pong(&payload, [0; 4]);
                    if framing::send(&mut *locked(&self.writer), &pong).is_err() {
                        break;
                    }
                }
                Ok(Received::Pong) => {}
                Ok(Received::Closed) | Err(_) => break,
            }
        }
        let mut pending = locked(&self.pending);
        pending.broken = true;
        for (_, waiter) in pending.waiting.drain() {
            let _ = waiter.send(Err(Failure::unanswered()));
        }
        drop(pending);
        // The threads it held are unloaded: whatever waits on its breaking
        // is told.
        locked(&self.unbroken).take();
    }

    /// One message read: an answer goes to its waiter; a request of the
    /// server's is declined at once; a notification is dropped.
    fn answered(&self, text: &str) {
        let Ok(incoming) = serde_json::from_str::<Incoming>(text) else {
            return;
        };
        let id = match (incoming.id, incoming.method) {
            (Some(id), Some(_)) => return self.decline(id),
            (Some(id), None) => id,
            (None, _) => return,
        };
        let Some(id) = id.as_u64() else {
            return;
        };
        let reply = match incoming.error {
            Some(refusal) => Err(Failure::Refused(refusal.code)),
            None => Ok(incoming.result.unwrap_or(Value::Null)),
        };
        if let Some(waiter) = locked(&self.pending).waiting.remove(&id) {
            let _ = waiter.send(reply);
        }
    }

    /// A request of the server's, an approval among them, declined: what
    /// Codex asked is not done, and the turn that asked goes on.
    fn decline(&self, id: Value) {
        let declined = json!({ "id": id, "error": {
            "code": DECLINED,
            "message": "the Codex Harness Nexus answers no request of the server's",
        } });
        let _ = self.write(&declined, 0, Duration::ZERO);
    }
}
