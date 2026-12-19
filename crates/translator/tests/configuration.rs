#![cfg(feature = "text")]
//! The tool that writes the Nexus's Matrix file: the archive it writes is the
//! one the Nexus reads.

use capsule::signal::{Latest, ModelId};
use codex_harness::matrix::Configuration;
use codex_harness::signal::Server;
use codex_harness_nexus_wire::matrix_file::MatrixFile;
use harness::{SessionId, Transcripts};
use std::process::Command;

/// One Latest for every Model, in the order of `capsule::EVERY_MODEL`.
const EVERY_LATEST: &str = "[ Fable.claude-fable-5-2 Opus.claude-opus-5-5 \
     Sonnet.claude-sonnet-5-5 Haiku.claude-haiku-5-5 Astra.gpt-6.3-astra \
     Sol.gpt-6.2-sol Luna.gpt-6-luna Terra.gpt-6.1-terra ]";

const EVERY_ID: [&str; 8] = [
    "claude-fable-5-2",
    "claude-opus-5-5",
    "claude-sonnet-5-5",
    "claude-haiku-5-5",
    "gpt-6.3-astra",
    "gpt-6.2-sol",
    "gpt-6-luna",
    "gpt-6.1-terra",
];

fn tool(arguments: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_codex-harness-configuration"))
        .args(arguments)
        .output()
        .expect("run the tool")
}

fn directory(label: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!(
        "codex-harness-configuration-{label}-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&path);
    std::fs::create_dir_all(&path).expect("test directory");
    path
}

fn configuration() -> Configuration {
    Configuration {
        server: Server("/run/codex.sock".into()),
        transcripts: Transcripts("/home/li/.codex/sessions".into()),
        latest_vector: EVERY_ID
            .into_iter()
            .zip([
                Latest::Fable,
                Latest::Opus,
                Latest::Sonnet,
                Latest::Haiku,
                Latest::Astra,
                Latest::Sol,
                Latest::Luna,
                Latest::Terra,
            ])
            .map(|(id, latest)| latest(ModelId(id.into())))
            .collect(),
    }
}

#[test]
fn the_file_it_writes_is_the_matrix_the_nexus_reads() {
    let directory = directory("written");
    let file = directory.join(codex_harness_nexus_wire::MATRIX_FILE_NAME);
    let output = tool(&[
        file.to_str().expect("path"),
        &format!("{{ /run/codex.sock /home/li/.codex/sessions {EVERY_LATEST} }}"),
    ]);
    assert!(output.status.success(), "{output:?}");
    let matrix = MatrixFile::at(&file).read_complete().expect("the archive");
    assert_eq!(matrix.configuration, configuration());
    assert!(matrix.sessions.0.is_empty() && matrix.resets.0.is_empty());
    assert!(!directory
        .join(format!(
            "{}.next",
            codex_harness_nexus_wire::MATRIX_FILE_NAME
        ))
        .exists());
    let _ = std::fs::remove_dir_all(directory);
}

#[test]
fn a_file_that_is_there_keeps_its_sessions_and_has_its_configuration_replaced() {
    let directory = directory("kept");
    let path = directory.join(codex_harness_nexus_wire::MATRIX_FILE_NAME);
    let file = MatrixFile::at(&path);
    let mut kept = codex_harness_nexus_wire::matrix_file::Matrix::of(configuration());
    kept.resets.0.push(SessionId("019b2f6e".into()));
    file.write(&kept).expect("a file");
    let output = tool(&[
        path.to_str().expect("path"),
        &format!("{{ /run/other.sock /other/sessions {EVERY_LATEST} }}"),
    ]);
    assert!(output.status.success(), "{output:?}");
    let matrix = file.read_complete().expect("the archive");
    assert_eq!(
        matrix.configuration.server,
        Server("/run/other.sock".into())
    );
    assert_eq!(matrix.resets, kept.resets);
    let _ = std::fs::remove_dir_all(directory);
}

#[test]
fn what_is_not_a_configuration_writes_nothing() {
    let directory = directory("refused");
    let file = directory.join(codex_harness_nexus_wire::MATRIX_FILE_NAME);
    let output = tool(&[
        file.to_str().expect("path"),
        "{ /run/codex.sock /sessions [ Haiku ] }",
    ]);
    assert!(!output.status.success());
    let incomplete = tool(&[
        file.to_str().expect("path"),
        "{ /run/codex.sock /sessions [ Haiku.claude-haiku-5-5 ] }",
    ]);
    assert!(!incomplete.status.success());
    assert!(!file.exists());
    assert!(!tool(&[]).status.success());
    let _ = std::fs::remove_dir_all(directory);
}
