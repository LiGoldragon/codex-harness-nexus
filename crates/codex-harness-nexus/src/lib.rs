//! The Codex Harness Nexus: what it remembers of each Codex session, how an
//! operation is attempted through its translator's emissions, folded,
//! committed whole and published, and how an emission that went unobserved is
//! told apart from every answer the translator gives; and the name its
//! sockets take.

mod generated {
    pub mod emission;
    pub mod folding;
    pub mod memory;
    pub mod operation;
    pub mod runtime;
}
mod carried;
mod diagnosing;
mod folded;
mod installing;
mod naming;
mod nexus;
mod store;
mod views;
mod watching;

pub const DIGEST: signal::ContractDigest = signal::Handshake::composed(
    generated::folding::DIGEST,
    &[generated::operation::DIGEST, generated::runtime::DIGEST],
);

pub use carried::Carried;
pub use diagnosing::Diagnosing;
pub use generated::emission;
pub use generated::folding::*;
pub use generated::memory::*;
pub use generated::operation::*;
pub use generated::runtime::*;
pub use installing::{Installing, Outcomes, Reaching};
pub use naming::CodexHarness;
pub use nexus::{ConfigurationReading, HarnessNexus, Locking, ReportFailing};
pub use store::{Familial, Opening, Store};
pub use watching::{
    Channelled, DirectoryWatch, Followed, Placement, Placing, Reach, Replacing, SessionsWatch,
    Settling, WatchWord, Watching,
};
