//! The Codex Harness Nexus's translator: the process in front of the Nexus
//! that speaks text for it on the serving every translator shares
//! (`translator-serving`), and carries each emission of the Nexus into the
//! world, reading Codex's own text, the rollout rows, its first session row
//! and the identity producer's answer, and installing the hooks into Codex's
//! homes with their trust. Its CLIs are on the client end
//! (`translator-client`), and so is the hook client, which reads Codex's hook
//! payload as the hook it reports.

mod generated {
    pub mod hook;
    pub mod rollout;
}
mod emitting;
mod hook;
mod installing;
mod rollout;
mod translating;

pub const DIGEST: signal::ContractDigest =
    signal::Handshake::composed(generated::rollout::DIGEST, &[generated::hook::DIGEST]);

pub use codex_harness_nexus::CodexHarness;
pub use generated::hook::*;
pub use generated::rollout::*;
pub use translating::CodexHarnessTranslator;
