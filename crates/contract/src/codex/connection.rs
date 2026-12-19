//! The one lasting connection to each Codex socket: a WebSocket over the
//! Unix socket, opened on the first emission that needs it, `initialize`d
//! once and kept open. A thread stays loaded on Codex's server only while
//! some connection subscribes to it, so the connection that started a thread
//! is the one that must outlast it.
//!
//! One emission's calls share its one time ([`Calls`]): the connect, the
//! upgrade, the `initialize`, each request's write and the wait for each
//! answer are bounded by what is left of it, and none is begun once it is
//! spent. Each request is written under a number of its own and waits for
//! the answer of that number: one that outlasts the time is unanswered, as
//! the call may have been made, its waiter forgotten, and the connection is
//! kept: shutting it would make Codex unload every thread it holds, and a
//! socket that answers late is not one that cannot be reached. Its answer,
//! when it comes, has no waiter and is dropped. A connection a write could
//! not be made whole on carries no frame after it: it is recycled, shut and
//! opened anew by the next emission. A thread of its own reads every frame, hands
//! each answer to its waiter, answers each ping, drops every notification,
//! and declines at once every request the server makes, an approval among
//! them, so no turn waits on an answer no one gives. When the connection
//! breaks, every waiter is told, and the next emission opens a new one.
//!
//! No lock is held while a connection opens: one socket that hangs holds no
//! emission to another back.
//!
//! Each thread Codex loaded for a connection, started or resumed on it, is
//! held by that connection until Codex lets it go. What a connection holds
//! is kept with its breaking: the read end of a pipe whose write end the
//! connection closes when it breaks, so a Follow of one of its threads can
//! wait on it beside the rollout. A thread Codex let go, unloaded or
//! archived, is held no more, and its rollout is remembered no more.

use super::framing::{self, Received};
use super::{duration, rollout, Deadline};
use crate::signal::Server;
use nexus::{Rejection, Unobserved};
use rustix::net::sockopt::Timeout;
use rustix::net::{AddressFamily, SocketAddrUnix, SocketFlags, SocketType};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use std::io::{PipeReader, PipeWriter};
use std::os::unix::net::UnixStream;
use std::sync::mpsc::{channel, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError};
use std::time::Duration;

/// What the translator names itself to Codex as: the `clientInfo.name` of its
/// `initialize`, the host of its upgrade, and the head of each idempotency
/// key it makes. Written once.
pub const CLIENT: &str = "codex-harness-nexus";

/// How a request of the server's is declined: JSON-RPC's code for a method
/// the client does not answer. Codex reads any error answer to an approval
/// as the approval denied.
const DECLINED: i64 = -32601;

/// What a request of the server's is declined with, beside its code.
const DECLINING: &str = "the Codex Harness Nexus answers no request of the server's";

/// Why a request had no answer to read.
#[derive(Debug, PartialEq, Eq)]
pub enum Failure {
    /// Codex refused the request, with this JSON-RPC error code.
    Refused(i64),
    /// No outcome was observed.
    Unobserved(Unobserved),
}

impl Failure {
    /// Nothing was done: the socket could not be connected to, so no request
    /// reached Codex. Only the connect itself fails so; every failure after
    /// the socket is reached is `unanswered`, or Codex's own refusal.
    fn unadmitted() -> Self {
        Self::Unobserved(Unobserved::Rejected(Rejection::Unadmitted))
    }

    /// The socket was reached, and the call may have been made.
    pub fn unanswered() -> Self {
        Self::Unobserved(Unobserved::Unanswered)
    }
}

type Reply = Result<Value, Failure>;

/// The requests waiting for their answers, by number.
struct Pending {
    waiting: HashMap<u64, Sender<Reply>>,
    last: u64,
    /// The connection is used no more: it broke, or a write on it could not
    /// be made whole, and it was shut. The next emission opens a new one.
    broken: bool,
}

/// One connection to one Server.
pub struct Connection {
    /// The socket it is open on, as reports name it.
    socket: String,
    writer: Mutex<UnixStream>,
    pending: Mutex<Pending>,
    /// The write end of the pipe that tells the connection broke, closed
    /// when it breaks.
    unbroken: Mutex<Option<PipeWriter>>,
    /// The read end of that pipe: it hangs up when the connection breaks.
    breaking: Arc<PipeReader>,
    /// How long a write of the connection's own may take, a pong or a
    /// declining, which no emission makes: the Server's time when it opened.
    time: Duration,
}

/// What tells, for each thread a connection holds, that the connection
/// broke: by the thread's id. A thread leaves it when Codex lets it go.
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

/// A request, as JSON-RPC writes it: its number, its method and, where it
/// has any, its params.
#[derive(Serialize)]
struct Request<'a, Params> {
    id: u64,
    method: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    params: Option<Params>,
}

/// A notification, which no answer follows.
#[derive(Serialize)]
struct Notification<'a> {
    method: &'a str,
}

/// The answer that declines a request of the server's, under its own id.
#[derive(Serialize)]
struct Declining {
    id: Value,
    error: Declined,
}

#[derive(Serialize)]
struct Declined {
    code: i64,
    message: &'static str,
}

/// What the translator tells Codex of itself as it opens a connection.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Initialize {
    client_info: ClientInfo,
}

#[derive(Serialize)]
struct ClientInfo {
    name: &'static str,
    version: &'static str,
}

fn locked<Held>(mutex: &Mutex<Held>) -> MutexGuard<'_, Held> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The calls one emission makes to its Server: they share the emission's one
/// time, the Server's Milliseconds from its beginning, the opening of a
/// connection among them.
pub struct Calls<'a> {
    server: &'a Server,
    deadline: Deadline,
}

impl<'a> Calls<'a> {
    /// The calls of an emission to the Server, begun now.
    pub fn to(server: &'a Server) -> Self {
        Self {
            server,
            deadline: Deadline::of(server),
        }
    }

    /// A request made on the connection to the Server, and its answer read
    /// within what is left of the emission's time.
    pub fn request<Params: Serialize>(
        &self,
        method: &str,
        params: Option<Params>,
    ) -> Result<Value, Failure> {
        Connection::to(self.server, &self.deadline)?.call(method, params, &self.deadline)
    }

    /// A request that loads a thread, made on the connection to the Server:
    /// where Codex answers it, the thread `loaded` reads from the answer is
    /// held by that connection from now.
    pub fn loading<Params: Serialize>(
        &self,
        method: &str,
        params: Params,
        loaded: impl FnOnce(&Value) -> Option<String>,
    ) -> Result<Value, Failure> {
        let connection = Connection::to(self.server, &self.deadline)?;
        let answer = connection.call(method, Some(params), &self.deadline)?;
        if let Some(thread) = loaded(&answer) {
            holding().insert(thread, Arc::clone(&connection.breaking));
        }
        Ok(answer)
    }

    /// A request that lets a thread go, made on the connection to the Server:
    /// where Codex answers it, no connection holds the thread any more, and
    /// its rollout is remembered no more, so nothing the translator keeps of
    /// a thread outlives its unloading or its end.
    pub fn letting_go<Params: Serialize>(
        &self,
        method: &str,
        params: Params,
        thread: &str,
    ) -> Result<Value, Failure> {
        let answer = self.request(method, Some(params))?;
        holding().remove(thread);
        rollout::forget(thread);
        Ok(answer)
    }
}

impl Connection {
    /// The connection to the Server's socket, opened and initialized within
    /// what is left of the time, and kept: the one that is open, or a new one
    /// when there is none. The connections are looked up under a lock that
    /// is not held while one opens.
    fn to(server: &Server, deadline: &Deadline) -> Result<Arc<Self>, Failure> {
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
        let connection = Self::opened(socket, deadline, duration(&server.milliseconds))?;
        let mut open = locked(open);
        // Another emission opened one meanwhile: that one is kept, and this
        // one, which holds no thread, is shut.
        if let Some(held) = unbroken(open.get(socket)) {
            connection.recycle();
            return Ok(held);
        }
        open.insert(socket.to_owned(), Arc::clone(&connection));
        Ok(connection)
    }

    /// What hangs up when the connection that holds the thread breaks, where
    /// a connection holds it.
    pub fn holding(thread: &str) -> Option<Arc<PipeReader>> {
        holding().get(thread).cloned()
    }

    /// The socket connected within the time left: the wait for a listener
    /// whose backlog is full is bounded too, by the socket's send timeout,
    /// which a Unix socket's connect waits by.
    fn connected(socket: &str, left: Duration) -> std::io::Result<UnixStream> {
        let descriptor = rustix::net::socket_with(
            AddressFamily::UNIX,
            SocketType::STREAM,
            SocketFlags::CLOEXEC,
            None,
        )?;
        rustix::net::sockopt::set_socket_timeout(&descriptor, Timeout::Send, Some(left))?;
        rustix::net::connect(&descriptor, &SocketAddrUnix::new(socket)?)?;
        Ok(UnixStream::from(descriptor))
    }

    /// A connection to the socket, connected, upgraded and initialized within
    /// what is left of the emission's time: each step is bounded by it, and
    /// none is begun once it is spent. The connection's reader reads without
    /// a bound once it is open; each answer is waited for within its call's
    /// time.
    ///
    /// Only the connect itself fails `Unadmitted`: the socket is not reached,
    /// and nothing was done. A failure after the socket is reached, at the
    /// upgrade or the `initialize`, a deadline spent between the steps
    /// included, is `Unanswered`, or the refusal Codex gave with its code:
    /// the socket answers, or may have, and is not one that cannot be
    /// reached.
    fn opened(socket: &str, deadline: &Deadline, time: Duration) -> Result<Arc<Self>, Failure> {
        let mut stream = deadline
            .left()
            .and_then(|left| Self::connected(socket, left).ok())
            .ok_or_else(Failure::unadmitted)?;
        let left = || deadline.left().ok_or_else(Failure::unanswered);
        let unanswered = |_| Failure::unanswered();
        stream
            .set_write_timeout(Some(left()?))
            .map_err(unanswered)?;
        framing::send(&mut stream, framing::upgrade_request(CLIENT).as_bytes())
            .map_err(unanswered)?;
        stream.set_read_timeout(Some(left()?)).map_err(unanswered)?;
        if !framing::upgraded(&mut stream).map_err(unanswered)? {
            return Err(Failure::unanswered());
        }
        stream.set_read_timeout(None).map_err(unanswered)?;
        let reading = stream.try_clone().map_err(unanswered)?;
        let (breaking, unbroken) = std::io::pipe().map_err(unanswered)?;
        let connection = Arc::new(Self {
            socket: socket.to_owned(),
            writer: Mutex::new(stream),
            pending: Mutex::new(Pending {
                waiting: HashMap::new(),
                last: 0,
                broken: false,
            }),
            unbroken: Mutex::new(Some(unbroken)),
            breaking: Arc::new(breaking),
            time,
        });
        let reader = Arc::clone(&connection);
        std::thread::spawn(move || reader.read(reading));
        let initialize = Initialize {
            client_info: ClientInfo {
                name: CLIENT,
                version: env!("CARGO_PKG_VERSION"),
            },
        };
        // Opened but not initialized: the socket was reached, so the failure
        // is the call's own, unanswered or Codex's refusal.
        let initialized = connection
            .call("initialize", Some(initialize), deadline)
            .and_then(|_| connection.notify("initialized", deadline));
        if let Err(failure) = initialized {
            connection.recycle();
            return Err(failure);
        }
        Ok(connection)
    }

    /// The connection used no more and shut: the next emission opens a new
    /// one, its reader ends and tells every waiter, and whatever waits on
    /// its breaking is told. Codex unloads every thread it held.
    fn recycle(&self) {
        locked(&self.pending).broken = true;
        let _ = locked(&self.writer).shutdown(std::net::Shutdown::Both);
    }

    /// The request written under a number of its own, and its answer waited
    /// for within what is left of the time. The socket was reached, so no
    /// failure here is `Unadmitted`: a request not written, for the time
    /// spent or the connection broken, is unanswered as well. A request whose
    /// answer outlasts the time is unanswered, as it may have been made, and its waiter is
    /// forgotten; the connection is kept, with every thread it holds. A
    /// request that cannot be written whole is unanswered too, and the
    /// connection, whose frames a part of one now breaks, is recycled.
    fn call<Params: Serialize>(
        &self,
        method: &str,
        params: Option<Params>,
        deadline: &Deadline,
    ) -> Result<Value, Failure> {
        let (sender, receiver) = channel();
        let id = {
            let mut pending = locked(&self.pending);
            if pending.broken {
                return Err(Failure::unanswered());
            }
            pending.last += 1;
            let id = pending.last;
            pending.waiting.insert(id, sender);
            id
        };
        let forget = || locked(&self.pending).waiting.remove(&id);
        let text = serde_json::to_string(&Request { id, method, params });
        let (Ok(text), Some(left)) = (text, deadline.left()) else {
            forget();
            return Err(Failure::unanswered());
        };
        if self.write(&text, id as u32, left).is_err() {
            forget();
            self.recycle();
            return Err(Failure::unanswered());
        }
        let answered = match deadline.left() {
            Some(left) => receiver.recv_timeout(left),
            None => Err(RecvTimeoutError::Timeout),
        };
        match answered {
            Ok(reply) => reply,
            Err(RecvTimeoutError::Timeout) => {
                forget();
                Err(Failure::unanswered())
            }
            Err(RecvTimeoutError::Disconnected) => Err(Failure::unanswered()),
        }
    }

    /// A notification, which no answer follows, written within what is left
    /// of the time; unanswered where it is not written.
    fn notify(&self, method: &str, deadline: &Deadline) -> Result<(), Failure> {
        let text = serde_json::to_string(&Notification { method });
        let (Ok(text), Some(left)) = (text, deadline.left()) else {
            return Err(Failure::unanswered());
        };
        self.write(&text, 0, left).map_err(|_| {
            self.recycle();
            Failure::unanswered()
        })
    }

    /// One message written whole as a client's text frame, within the time.
    fn write(&self, text: &str, mask: u32, time: Duration) -> std::io::Result<()> {
        self.send(&framing::client_text(text, mask.to_be_bytes()), time)
    }

    /// One frame written whole, within the time: a socket that takes nothing
    /// for that long is not waited on.
    fn send(&self, frame: &[u8], time: Duration) -> std::io::Result<()> {
        let mut writer = locked(&self.writer);
        writer.set_write_timeout(Some(time))?;
        framing::send(&mut *writer, frame)
    }

    /// Reads every frame of the connection until it ends, then tells every
    /// waiter that it did. A message longer than a signal can be is dropped
    /// and reported: no more of it is held than a signal's maximum.
    fn read(&self, mut stream: UnixStream) {
        loop {
            match framing::receive(&mut stream, signal::MAXIMUM_SIGNAL_BYTES) {
                Ok(Received::Text(text)) => self.answered(&text),
                Ok(Received::Ping(payload)) => {
                    if self.send(&framing::pong(&payload, [0; 4]), self.time).is_err() {
                        self.recycle();
                        break;
                    }
                }
                Ok(Received::Pong) => {}
                Ok(Received::Oversized(length)) => eprintln!(
                    "Codex Harness translator dropped a message of {length} bytes from {}: longer than a signal's {} bytes",
                    self.socket,
                    signal::MAXIMUM_SIGNAL_BYTES
                ),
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
    /// Codex asked is not done, and the turn that asked goes on. A declining
    /// that cannot be written whole leaves the connection unusable: it is
    /// recycled.
    fn decline(&self, id: Value) {
        let declining = Declining {
            id,
            error: Declined {
                code: DECLINED,
                message: DECLINING,
            },
        };
        let written = serde_json::to_string(&declining)
            .map_err(std::io::Error::other)
            .and_then(|text| self.write(&text, 0, self.time));
        if written.is_err() {
            self.recycle();
        }
    }
}
