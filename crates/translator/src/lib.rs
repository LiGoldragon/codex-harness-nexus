//! The shared translator serves the Codex Harness Nexus's two calls and its
//! native emission: Codex's own socket and its rollouts.
use codex_harness_nexus_wire::CodexHarnessNexus;
use translator_serving::Translator;

pub struct CodexHarnessTranslator;

impl Translator for CodexHarnessTranslator {
    type Component = CodexHarnessNexus;
}

#[cfg(feature = "text")]
impl translator_serving::Translating for CodexHarnessTranslator {
    type PublicCall = codex_harness::signal::Input;
    type MetaCall = codex_harness::meta::Input;
    type Emission = codex_harness::emission::Emission;
}
