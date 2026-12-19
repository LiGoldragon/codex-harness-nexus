//! Every word Codex and its rollout are called by, and every word they answer
//! with: the translator's alone.
//!
//! - [`framing`]: a WebSocket frame, as Codex's app-server speaks over its
//!   Unix socket, one JSON-RPC message to a text frame.
//! - [`connection`]: the one lasting connection to each socket, opened on its
//!   first use, kept open, its answers matched to their requests by id, each
//!   waited for within the Server's time, and each request of Codex's own
//!   declined at once.
//! - [`rollout`]: a session's rollout, found under the transcripts, waited
//!   on, and read into events.
//! - [`emitting`]: each emission, made of those and turned into the outcome the
//!   Nexus matches on.
//!
//! How an emission ends, as the translator module of vision translator 0
//! draws it:
//! - Codex answers: the emission's own outcome, read from its answer where the
//!   outcome carries something;
//! - Codex refuses with a JSON-RPC error: the emission's `Un…` outcome,
//!   carrying Codex's error code, and no other number;
//! - the socket cannot be connected to, within the emission's time: no
//!   outcome, `Unobserved.Rejected.Unadmitted`, as nothing was done; this is
//!   the only way an emission is `Unadmitted`;
//! - the socket is reached, and then it does not take the upgrade, does not
//!   answer the `initialize` within the emission's time, the time is spent
//!   between the steps or before a request is written, the connection
//!   breaks, the answer cannot be read, or it does not come within the
//!   emission's time: no outcome, `Unobserved.Unanswered`, as the call may
//!   have been made.
//!
//! One emission has one time, the Server's Milliseconds, from its beginning:
//! every call it makes, the opening of a connection among them, shares it
//! ([`Deadline`]), so an emission of two calls, or of many pages, takes no
//! longer than its Server's time.

pub mod connection;
pub mod emitting;
pub mod framing;
pub mod rollout;

use std::time::{Duration, Instant};

/// A time carried in the Signal, as the operating system waits for it; one
/// below zero is none.
pub(crate) fn duration(milliseconds: &capsule::signal::Milliseconds) -> std::time::Duration {
    std::time::Duration::from_millis(u64::try_from(milliseconds.0).unwrap_or(0))
}

/// When one emission's time ends: every read, write and connect it makes is
/// bounded by what is left of it. A Server's time of zero or less leaves
/// nothing: no call to it is begun, and nothing is done.
#[derive(Clone, Copy, Debug)]
pub struct Deadline(Instant);

impl Deadline {
    /// The deadline of an emission to the Server, begun now.
    pub fn of(server: &crate::signal::Server) -> Self {
        Self(Instant::now() + duration(&server.milliseconds))
    }

    /// What is left of the time, where anything is: none once it has passed.
    pub fn left(&self) -> Option<Duration> {
        Some(self.0.saturating_duration_since(Instant::now())).filter(|left| !left.is_zero())
    }
}
