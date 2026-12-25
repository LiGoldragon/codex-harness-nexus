//! The Codex Harness Nexus's translator as the shared serving runs it: its
//! public and meta text over the Nexus's two contracts, and its answer to
//! each emission. It keeps nothing: the budget its text is read within is
//! the shared serving's, from the bootstrap.

use codex_harness_nexus::CodexHarness;
use codex_harness_nexus::emission::{Emission, Emitted, Outcome};
use meta_signal_codex_harness_nexus as meta;
use nexus::Unobserved;
use shared_translator::Caller;
use signal_codex_harness_nexus::{Input, Output};
use translator_serving::{
    EmissionAnswering, MetaTranslating, NexusFailure, PublicTranslating, Translator,
    TranslatorBootstrap,
};

/// The Codex Harness Nexus's translator process: it speaks text for the
/// Nexus, and carries every emission of the Nexus into the world.
pub struct CodexHarnessTranslator;

/// Carries a typed emission into the translator's world.
pub(crate) trait Emitting: Emitted {
    fn emit(&self, translator: &CodexHarnessTranslator) -> Self::Outcome;
}

/// The translator a bootstrap starts: ready at once, holding nothing; the
/// bootstrap's text limits are read by the shared serving alone.
impl From<&TranslatorBootstrap> for CodexHarnessTranslator {
    fn from(_bootstrap: &TranslatorBootstrap) -> Self {
        Self
    }
}

impl Translator for CodexHarnessTranslator {
    type Component = CodexHarness;
}

/// The ordinary lane carries the public contract's own query: the Nexus's
/// public socket keeps nobody out and answers every query it is sent, so the
/// caller is answered for here and goes no further.
impl PublicTranslating for CodexHarnessTranslator {
    type PublicInput = Input;
    type PublicOutput = Output;
    type PublicCall = Input;
    type PublicResponse = Output;

    fn public_call(_caller: Caller, input: Input) -> Input {
        input
    }

    fn public_answered(response: Output) -> Result<Output, NexusFailure> {
        Ok(response)
    }
}

/// Every setting, and the subscription, is the Nexus's, carried to its meta
/// socket as it was read, each answer written back as it came. The text
/// budget is the Nexus's to keep and answer, and bounds no parsing yet: the
/// translator reads the budget its bootstrap names.
impl MetaTranslating for CodexHarnessTranslator {
    type MetaInput = meta::Input;
    type MetaOutput = meta::Output;
    type MetaCall = meta::Input;
    type MetaResponse = meta::Output;

    fn meta_call(_caller: Caller, input: meta::Input) -> meta::Input {
        input
    }

    fn meta_answered(response: meta::Output) -> Result<meta::Output, NexusFailure> {
        Ok(response)
    }
}

/// Each emission is one typed value; this is the one place that turns it
/// into its call, and the call's outcome into the value sent back.
impl EmissionAnswering for CodexHarnessTranslator {
    type Emission = Emission;
    type Outcome = Outcome;

    fn emitted(&self, emission: Emission) -> Result<Outcome, Unobserved> {
        Ok(match emission {
            Emission::FindRollout(finding) => Outcome::RolloutFinding(finding.emit(self)),
            Emission::ClaimIdentity(claim) => Outcome::IdentityClaim(claim.emit(self)),
            Emission::ReadRollout(watch) => Outcome::RolloutReading(watch.emit(self)),
            Emission::IdentifyRollout(path) => Outcome::RolloutIdentity(path.emit(self)),
            Emission::Install(install) => Outcome::Installing(install.emit(self)),
        })
    }
}
