//! Writes the first Matrix file the Codex Harness Nexus starts from, where
//! there is none.
//!
//! `codex-harness-configuration <file> '<Configuration datom>'`, for example
//! `codex-harness-configuration ~/.local/state/nexus/main/codex-harness-matrix.signal
//! '{ { /run/user/1000/codex.sock 60000 } /home/li/.codex/sessions [ { Fable.Low claude-fable-5-2 } … { Terra.Low gpt-6.1-terra } ] 600000 }'`:
//! the Server, its socket and how long a call to it may take; the
//! transcripts; the Latests, each a model at any one of its efforts and its
//! id, one for a model's variant at most (the last written stands), a model
//! with none not launched; and how long a Follow waits for its rollout to
//! grow, above zero. Every value is given here: none is written in code.
//! A Follow time of zero or less is refused, and nothing is written: the
//! Nexus would not start from it.
//!
//! A Server time of zero or less is written, as the Nexus keeps one, and
//! reported: it leaves no call to that Server any time.
//!
//! Only the Nexus writes over its Matrix file. Where a file is there, of any
//! format, this tool refuses and writes nothing, before it writes anything
//! of its own; its own bytes are staged in a file named after its process,
//! never the Nexus's, so a Nexus writing at the same time loses nothing.
//! Every change after the first is a Configure on the Nexus's meta socket. A place whose file is of
//! an earlier format is given a new one here once that file is taken away.
use codex_harness::matrix::Configuration;
use codex_harness_nexus_wire::matrix_file::{Matrix, MatrixFile};
use translator_serving::{Budgeting, ValidTextBudget};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut arguments = std::env::args().skip(1);
    let (Some(path), Some(text), None) = (arguments.next(), arguments.next(), arguments.next())
    else {
        return Err("usage: codex-harness-configuration <file> '<Configuration datom>'".into());
    };
    let configuration =
        shared_translator::decode::<Configuration>(&text, &mut ValidTextBudget::MAXIMUM.budget())
            .map_err(|error| format!("not a Configuration: {error:?}"))?;
    if configuration.server.milliseconds.0 <= 0 {
        eprintln!(
            "a Server time of {}, zero or less, leaves no call to {} any time",
            configuration.server.milliseconds.0, configuration.server.socket.0
        );
    }
    // Refused as the file tells it: a file there, or a Follow time of zero
    // or less.
    MatrixFile::at(path)
        .create(&Matrix::of(configuration))
        .map_err(|error| error.to_string())?;
    Ok(())
}
