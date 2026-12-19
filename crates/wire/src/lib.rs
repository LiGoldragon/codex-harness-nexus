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

#[cfg(test)]
mod tests {
    use signal::{ContractDigest, Contracted, Handshake, HandshakeReceipt};

    /// These two values identify the 1.1.0 wire to outside clients: the
    /// public socket's greeting and the meta socket's, each the digest of its
    /// contract and of the contracts it imports.
    #[test]
    fn both_sockets_greet_the_release_peer() {
        assert_eq!(
            codex_harness::signal::Input::greeting().contract_digest,
            ContractDigest(-4_451_012_171_367_833_990)
        );
        assert_eq!(
            codex_harness::meta::Input::greeting().contract_digest,
            ContractDigest(-8_982_021_780_739_134_497)
        );
    }

    /// The public contract covers what it imports, so a change in the
    /// harness, the Loom, the Capsule or the message contract changes the
    /// greeting.
    #[test]
    fn the_public_contract_covers_what_it_imports() {
        assert_eq!(
            codex_harness::signal::DIGEST,
            Handshake::composed(
                ContractDigest(-684_340_208_473_657_994),
                &[
                    nexus::DIGEST,
                    harness::DIGEST,
                    loom::DIGEST,
                    capsule::signal::DIGEST,
                    message::signal::DIGEST,
                ],
            ),
        );
    }

    #[test]
    fn a_peer_on_another_contract_is_refused_with_the_current_digest() {
        let other = Handshake {
            contract_digest: ContractDigest(1),
        };
        assert_eq!(
            codex_harness::signal::Input::receipt(&other),
            HandshakeReceipt::ContractMismatch(codex_harness::signal::DIGEST)
        );
        assert_eq!(
            codex_harness::signal::Input::receipt(&codex_harness::meta::Input::greeting()),
            HandshakeReceipt::ContractMismatch(codex_harness::signal::DIGEST)
        );
        assert_eq!(
            codex_harness::meta::Input::receipt(&codex_harness::signal::Input::greeting()),
            HandshakeReceipt::ContractMismatch(codex_harness::meta::DIGEST)
        );
    }

    #[test]
    fn sockets_are_named_after_the_codex_harness_nexus() {
        let names = crate::socket_names();
        assert_eq!(names.public_nexus_socket.0, "codex-harness.sock");
        assert_eq!(names.meta_nexus_socket.0, "codex-harness-meta.sock");
        assert_eq!(
            names.public_translator_socket.0,
            "codex-harness-translator.sock"
        );
        assert_eq!(
            names.meta_translator_socket.0,
            "codex-harness-meta-translator.sock"
        );
    }

    #[test]
    fn the_matrix_file_is_named_for_the_codex_harness() {
        assert_eq!(crate::MATRIX_FILE_NAME, "codex-harness-matrix.signal");
    }
}
