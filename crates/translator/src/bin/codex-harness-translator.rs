use codex_harness_translator::CodexHarnessTranslator;
use translator_serving::{TranslatorError, TranslatorRunning};

fn main() -> Result<(), TranslatorError> {
    match TranslatorRunning::run(CodexHarnessTranslator)? {}
}
