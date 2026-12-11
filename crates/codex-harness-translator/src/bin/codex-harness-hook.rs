//! The hook client: Codex runs it at each hook it is installed for, with the
//! hook's JSON on its standard input. It reports the hook to the Nexus on the
//! translator's public text lane, prints nothing, and ends with 0 whatever
//! happened, so that no hook of ours stops Codex.

use std::io::Read;
use std::process::ExitCode;

use codex_harness_translator::{CodexHarness, HookInterpretable, HookPayload};
use signal_codex_harness_nexus::Input;
use translator_client::{
    ConfigurationFile, ConfigurationLocating, ConfigurationReading, TextClient, TextLane,
    TextRequesting, TranslatorPlacing,
};

fn main() -> ExitCode {
    let mut payload = String::new();
    if std::io::stdin().read_to_string(&mut payload).is_ok()
        && let Ok(hook) = HookPayload(payload).hook()
        && let Ok(configuration) = ConfigurationFile::of_process::<CodexHarness>()
        && let Ok(configured) = configuration.read()
        && let Ok(client) = TextClient::placed::<CodexHarness>(
            &configured.place_name.0,
            TextLane::PublicText,
            signal::MAXIMUM_SIGNAL_BYTES,
        )
    {
        let _ = client.request(&shared_translator::encode(&Input::Report(hook)));
    }
    ExitCode::SUCCESS
}
