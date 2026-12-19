use codex_harness_nexus_wire::CodexHarnessNexus;
use translator_client::{TextCommand, TextInvocation, TextLane};

fn main() -> std::process::ExitCode {
    TextInvocation::run::<CodexHarnessNexus>(TextLane::PublicText, std::env::args().skip(1))
}
