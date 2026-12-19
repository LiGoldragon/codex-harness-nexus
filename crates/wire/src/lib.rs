//! The Codex Harness Nexus's own wire: its name, which its sockets are named
//! after, and the file its whole Matrix is kept in. The exchange layer, the
//! lanes and the admission they share are every Nexus's, in `nexus-exchange`,
//! and the bootstrap a Nexus starts with is every Nexus's, in `nexus-serving`.
//! The two calls its sockets answer are the contracts' own bare signals.

pub mod matrix_file;

pub use nexus_exchange::ValidAdmission;

use nexus_exchange::{ComponentName, ComponentTitle, Named, SocketNaming};

/// The Codex Harness Nexus, which its sockets are named after.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CodexHarnessNexus;

impl Named for CodexHarnessNexus {
    fn name() -> ComponentName {
        ComponentName("codex-harness".into())
    }

    fn title() -> ComponentTitle {
        ComponentTitle("Codex Harness Nexus".into())
    }
}

pub fn socket_names() -> nexus_exchange::SocketNames {
    CodexHarnessNexus::name().socket_names()
}

/// The name of the file, in the place's state directory, that holds the
/// Nexus's whole Matrix: an archive of [`matrix_file::Matrix`].
pub const MATRIX_FILE_NAME: &str = "codex-harness-matrix.signal";
