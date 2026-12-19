//! Every word Codex and its rollout are called by, and every word they answer
//! with: the translator's alone.
//!
//! - [`framing`]: a WebSocket frame, as Codex's app-server speaks over its
//!   Unix socket, one JSON-RPC message to a text frame.
//! - [`connection`]: the one lasting connection to each Server, opened on its
//!   first use, kept open, its answers matched to their requests by id.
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
//! - the Server cannot be reached, or does not take the upgrade: no outcome,
//!   `Unobserved.Rejected.Unadmitted`, as nothing was done;
//! - the connection breaks after the request was written, or the answer
//!   cannot be read: no outcome, `Unobserved.Unanswered`, as the call may
//!   have been made.

pub mod connection;
pub mod emitting;
pub mod framing;
pub mod rollout;
