//! The one lasting connection to each Codex Server: a WebSocket over its Unix
//! socket, opened on the first emission that needs it, `initialize`d once and
//! kept open. A thread stays loaded on Codex's server only while some
//! connection subscribes to it, so the connection that started a thread is the
//! one that must outlast it.
//!
//! Each request is written under a number of its own and waits for the answer
//! of that number; a thread of its own reads every frame, hands each answer to
//! its waiter, answers each ping, and drops every notification and every
//! request the server makes. When the connection breaks, every waiter is
//! told, and the next emission opens a new one.
//!
//! Each thread Codex loaded for a connection, started or resumed on it, is
//! held by that connection until Codex lets it go. What a connection holds
//! is kept with its breaking: the read end of a pipe whose write end the
//! connection closes when it breaks, so a Follow of one of its threads can
//! wait on it beside the rollout.

use super::framing::{self, Received};
use nexus::{Rejection, Unobserved};
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::io::{PipeReader, PipeWriter};
use std::os::unix::net::UnixStream;
use std::sync::mpsc::{channel, Sender};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError};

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

/// What Codex answers a request with: its number, and its result or its
/// error. A notification and a request of the server's carry a `method`.
#[derive(Deserialize)]
struct Incoming {
    id: Option<u64>,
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
    /// The connection to the Server, opened and initialized, and kept: the
    /// one that is open, or a new one when there is none.
    pub fn to(server: &str) -> Result<Arc<Self>, Failure> {
        static OPEN: OnceLock<Mutex<HashMap<String, Arc<Connection>>>> = OnceLock::new();
        let mut open = locked(OPEN.get_or_init(Default::default));
        if let Some(held) = open.get(server) {
            if !locked(&held.pending).broken {
                return Ok(Arc::clone(held));
            }
        }
        let connection = Self::opened(server)?;
        open.insert(server.to_owned(), Arc::clone(&connection));
        Ok(connection)
    }

    /// A request made on the connection to the Server, and its answer read.
    pub fn request(server: &str, method: &str, params: Value) -> Result<Value, Failure> {
        Self::to(server)?.call(method, params)
    }

    /// A request that loads a thread, made on the connection to the Server:
    /// where Codex answers it, the thread `loaded` reads from the answer is
    /// held by that connection from now.
    pub fn loading(
        server: &str,
        method: &str,
        params: Value,
        loaded: impl FnOnce(&Value) -> Option<String>,
    ) -> Result<Value, Failure> {
        let connection = Self::to(server)?;
        let answer = connection.call(method, params)?;
        if let Some(thread) = loaded(&answer) {
            holding().insert(thread, Arc::clone(&connection.breaking));
        }
        Ok(answer)
    }

    /// A request that lets a thread go, made on the connection to the Server:
    /// where Codex answers it, no connection holds the thread any more.
    pub fn letting_go(
        server: &str,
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

    fn opened(server: &str) -> Result<Arc<Self>, Failure> {
        let mut stream = UnixStream::connect(server).map_err(|_| Failure::unadmitted())?;
        framing::send(&mut stream, framing::upgrade_request().as_bytes())
            .map_err(|_| Failure::unadmitted())?;
        if !framing::upgraded(&mut stream).map_err(|_| Failure::unadmitted())? {
            return Err(Failure::unadmitted());
        }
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
        connection.call(
            "initialize",
            json!({ "clientInfo": {
                "name": "codex-harness-nexus",
                "version": env!("CARGO_PKG_VERSION"),
            } }),
        )?;
        connection.notify("initialized")?;
        Ok(connection)
    }

    /// The request written under a number of its own, and its answer waited
    /// for.
    fn call(&self, method: &str, params: Value) -> Result<Value, Failure> {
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
        if self.write(&message, id as u32).is_err() {
            locked(&self.pending).waiting.remove(&id);
            return Err(Failure::unanswered());
        }
        receiver
            .recv()
            .unwrap_or_else(|_| Err(Failure::unanswered()))
    }

    /// A notification, which no answer follows.
    fn notify(&self, method: &str) -> Result<(), Failure> {
        self.write(&json!({ "method": method }), 0)
            .map_err(|_| Failure::unanswered())
    }

    fn write(&self, message: &Value, mask: u32) -> std::io::Result<()> {
        let frame = framing::client_text(&message.to_string(), mask.to_be_bytes());
        framing::send(&mut *locked(&self.writer), &frame)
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

    /// One message read: an answer goes to its waiter; anything else is
    /// dropped.
    fn answered(&self, text: &str) {
        let Ok(incoming) = serde_json::from_str::<Incoming>(text) else {
            return;
        };
        let (Some(id), None) = (incoming.id, incoming.method) else {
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
}
