//! Writes the Matrix file the Codex Harness Nexus starts from.
//!
//! `codex-harness-configuration <file> '<Configuration datom>'`, for example
//! `codex-harness-configuration ~/.local/state/nexus/main/codex-harness-matrix.signal
//! '{ /run/user/1000/codex.sock /home/li/.codex/sessions [ Fable.claude-fable-5-2 … Terra.gpt-6.1-terra ] }'`,
//! the Server, the transcripts, and one Latest for every Model. A file that
//! is there keeps the sessions it holds: only its configuration is replaced.
//! The file is written whole, beside itself and then renamed over it.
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
    let file = MatrixFile::at(path);
    let matrix = if file.exists() {
        Matrix {
            configuration,
            ..file.read()?
        }
    } else {
        Matrix::of(configuration)
    };
    file.write(&file.complete(matrix)?)?;
    Ok(())
}
