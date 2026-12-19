#![cfg(feature = "text")]
//! The tool that writes the Nexus's Matrix file: the archive it writes is the
//! one the Nexus reads.

use capsule::signal::{Latest, Model, ModelId, QuintupleEffort, SextupleEffort};
use codex_harness::matrix::Configuration;
use codex_harness::signal::Server;
use codex_harness_nexus_wire::matrix_file::MatrixFile;
use harness::{SessionId, Transcripts};
use std::process::Command;

/// One Latest for every variant of Model, each at one of its efforts.
const EVERY_LATEST: &str = "[ { Fable.Low claude-fable-5-2 } { Opus.Medium claude-opus-5-5 } \
     { Sonnet.High claude-sonnet-5-5 } { Haiku.Max claude-haiku-5-5 } \
     { Astra.Medium gpt-6.3-astra } { Sol.Ultra gpt-6.2-sol } \
     { Luna.ExtraHigh gpt-6-luna } { Terra.Low gpt-6.1-terra } ]";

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

fn latest(model: Model, id: &str) -> Latest {
    Latest {
        model,
        model_id: ModelId(id.into()),
    }
}

fn configuration() -> Configuration {
    Configuration {
        server: Server("/run/codex.sock".into()),
        transcripts: Transcripts("/home/li/.codex/sessions".into()),
        latest_vector: vec![
            latest(Model::Fable(QuintupleEffort::Low), "claude-fable-5-2"),
            latest(Model::Opus(QuintupleEffort::Medium), "claude-opus-5-5"),
            latest(Model::Sonnet(QuintupleEffort::High), "claude-sonnet-5-5"),
            latest(Model::Haiku(QuintupleEffort::Max), "claude-haiku-5-5"),
            latest(Model::Astra(SextupleEffort::Medium), "gpt-6.3-astra"),
            latest(Model::Sol(SextupleEffort::Ultra), "gpt-6.2-sol"),
            latest(Model::Luna(QuintupleEffort::ExtraHigh), "gpt-6-luna"),
            latest(Model::Terra(SextupleEffort::Low), "gpt-6.1-terra"),
        ],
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
    let matrix = MatrixFile::at(&file).read().expect("the archive");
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
    let matrix = file.read().expect("the archive");
    assert_eq!(
        matrix.configuration.server,
        Server("/run/other.sock".into())
    );
    assert_eq!(matrix.resets, kept.resets);
    let _ = std::fs::remove_dir_all(directory);
}

#[test]
fn a_configuration_may_hold_a_latest_for_some_models_and_one_for_a_variant_at_most() {
    let directory = directory("partial");
    let file = directory.join(codex_harness_nexus_wire::MATRIX_FILE_NAME);
    let output = tool(&[
        file.to_str().expect("path"),
        "{ /run/codex.sock /sessions [ { Haiku.Low claude-haiku-5-5 } { Astra.Low gpt-6.2-astra } { Astra.Ultra gpt-6.3-astra } ] }",
    ]);
    assert!(output.status.success(), "{output:?}");
    let matrix = MatrixFile::at(&file).read().expect("the archive");
    assert_eq!(
        matrix.configuration.latest_vector,
        vec![
            latest(Model::Haiku(QuintupleEffort::Low), "claude-haiku-5-5"),
            latest(Model::Astra(SextupleEffort::Ultra), "gpt-6.3-astra"),
        ]
    );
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
    // A Latest of the old form, a variant and an id alone, is not one.
    let old = tool(&[
        file.to_str().expect("path"),
        "{ /run/codex.sock /sessions [ Haiku.claude-haiku-5-5 ] }",
    ]);
    assert!(!old.status.success());
    assert!(!file.exists());
    assert!(!tool(&[]).status.success());
    let _ = std::fs::remove_dir_all(directory);
}
