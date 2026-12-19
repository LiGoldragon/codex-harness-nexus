//! A session's rollout: the file Codex writes one JSON row to a line of, from
//! its beginning to the session's end, under the transcripts as
//! `YYYY/MM/DD/rollout-<timestamp>-<thread id>.jsonl`.
//!
//! A Follow finds the rollout, waits on the kernel until it is longer than the
//! offset read so far, reads to the last whole line, reads each row by its
//! `payload.type` into a row type of this module's own, tells the events the
//! rows mean, and drops the rows.

use harness::{Event, Offset, Tokens};
use rustix::fs::inotify;
use serde::Deserialize;
use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom};
use std::os::fd::OwnedFd;
use std::path::{Path, PathBuf};

/// How many directories below the transcripts a rollout lies: the year, the
/// month and the day.
const DEPTH: usize = 3;

/// What a rollout told, from an offset: the events its new rows mean, and the
/// offset after the last whole line read.
#[derive(Debug, PartialEq, Eq)]
pub struct Followed {
    pub events: Vec<Event>,
    pub offset: Offset,
}

/// One row of a rollout: its payload, told by its type. A row of any other
/// type is [`Payload::Other`].
#[derive(Deserialize)]
struct Row {
    payload: Payload,
}

#[derive(Deserialize)]
#[serde(tag = "type")]
enum Payload {
    #[serde(rename = "task_started")]
    TaskStarted {},
    #[serde(rename = "token_count")]
    TokenCount { info: Option<Counted> },
    #[serde(rename = "task_complete")]
    TaskComplete {},
    #[serde(rename = "turn_aborted")]
    TurnAborted {},
    #[serde(other)]
    Other,
}

/// What a `token_count` row counts: the tokens of the last request.
#[derive(Deserialize)]
struct Counted {
    last_token_usage: Usage,
}

#[derive(Deserialize)]
struct Usage {
    input_tokens: i64,
}

impl Row {
    /// The row a line is, or none for a line that is no row of a rollout.
    fn read(line: &str) -> Option<Self> {
        serde_json::from_str(line).ok()
    }

    /// The event the row means, if it means one.
    fn event(self) -> Option<Event> {
        match self.payload {
            Payload::TaskStarted {} => Some(Event::PromptSubmitted),
            Payload::TokenCount {
                info: Some(counted),
            } => Some(Event::ContextSize(Tokens(
                counted.last_token_usage.input_tokens,
            ))),
            Payload::TaskComplete {} => Some(Event::TurnEnded),
            Payload::TurnAborted {} => Some(Event::Interrupted),
            Payload::TokenCount { info: None } | Payload::Other => None,
        }
    }
}

/// The events the lines of a rollout mean, in order.
pub fn events(lines: &str) -> Vec<Event> {
    lines
        .lines()
        .filter_map(Row::read)
        .filter_map(Row::event)
        .collect()
}

/// The directories that lie under `root`, `depth` levels down at most, and
/// `root` itself.
fn tree(root: &Path, depth: usize) -> Vec<PathBuf> {
    let mut directories = vec![root.to_path_buf()];
    if depth > 0 {
        if let Ok(entries) = std::fs::read_dir(root) {
            for entry in entries.flatten() {
                if entry.file_type().is_ok_and(|kind| kind.is_dir()) {
                    directories.extend(tree(&entry.path(), depth - 1));
                }
            }
        }
    }
    directories
}

/// The rollout of the session, where it exists: the file under the
/// transcripts whose name ends in the session's id.
fn found(transcripts: &Path, session: &str) -> Option<PathBuf> {
    let ending = format!("-{session}.jsonl");
    tree(transcripts, DEPTH)
        .into_iter()
        .filter_map(|directory| std::fs::read_dir(directory).ok())
        .flatten()
        .flatten()
        .find(|entry| {
            entry
                .file_name()
                .to_str()
                .is_some_and(|name| name.starts_with("rollout-") && name.ends_with(&ending))
        })
        .map(|entry| entry.path())
}

/// Blocks until the kernel says something happened under what is watched.
fn wait(watching: &OwnedFd) -> io::Result<()> {
    let mut events = [0u8; 4096];
    rustix::io::read(watching, &mut events)?;
    Ok(())
}

/// The rollout of the session, waited for until it exists. Every directory
/// under the transcripts is watched for what is created in it, or, where the
/// transcripts are not there yet, the nearest directory that is.
fn rollout(transcripts: &Path, session: &str) -> io::Result<PathBuf> {
    let watching = inotify::init(inotify::CreateFlags::CLOEXEC)?;
    loop {
        // Watched before it is looked at, so what is created between the two
        // is not missed.
        let existing: Vec<PathBuf> = if transcripts.is_dir() {
            tree(transcripts, DEPTH)
        } else {
            transcripts
                .ancestors()
                .find(|ancestor| ancestor.is_dir())
                .map(|nearest| vec![nearest.to_path_buf()])
                .ok_or(io::ErrorKind::NotFound)?
        };
        for directory in existing {
            inotify::add_watch(
                &watching,
                &directory,
                inotify::WatchFlags::CREATE | inotify::WatchFlags::MOVED_TO,
            )?;
        }
        if let Some(path) = found(transcripts, session) {
            return Ok(path);
        }
        wait(&watching)?;
    }
}

/// The whole lines of the file after the offset, when there are any.
fn whole_lines(path: &Path, offset: i64) -> io::Result<Option<Vec<u8>>> {
    let mut file = File::open(path)?;
    let from = u64::try_from(offset).unwrap_or(0);
    if file.metadata()?.len() <= from {
        return Ok(None);
    }
    file.seek(SeekFrom::Start(from))?;
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes)?;
    Ok(bytes
        .iter()
        .rposition(|byte| *byte == b'\n')
        .map(|last| bytes[..=last].to_vec()))
}

/// What the session's rollout tells after the offset, waiting for the rollout
/// to exist and to be longer than the offset by a whole line.
pub fn follow(transcripts: &str, session: &str, offset: Offset) -> io::Result<Followed> {
    let path = rollout(Path::new(transcripts), session)?;
    let watching = inotify::init(inotify::CreateFlags::CLOEXEC)?;
    loop {
        // Watched before it is measured, as the directories are.
        inotify::add_watch(&watching, &path, inotify::WatchFlags::MODIFY)?;
        if let Some(lines) = whole_lines(&path, offset.0)? {
            let read = i64::try_from(lines.len()).unwrap_or(i64::MAX);
            return Ok(Followed {
                events: events(&String::from_utf8_lossy(&lines)),
                offset: Offset(offset.0.saturating_add(read)),
            });
        }
        wait(&watching)?;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const STARTED: &str = r#"{"timestamp":"2026-12-18T16:02:31.854Z","ordinal":1,"type":"event_msg","payload":{"type":"task_started","turn_id":"01a289e4","root_turn_id":"01a289e4"}}"#;
    const COUNTED: &str = r#"{"timestamp":"2026-12-18T16:02:36.932Z","ordinal":21,"type":"event_msg","payload":{"type":"token_count","info":{"total_token_usage":{"input_tokens":35460},"last_token_usage":{"input_tokens":20211,"output_tokens":280},"model_context_window":475000},"rate_limits":null}}"#;
    const UNCOUNTED: &str = r#"{"type":"event_msg","payload":{"type":"token_count","info":null}}"#;
    const COMPLETE: &str = r#"{"type":"event_msg","payload":{"type":"task_complete","turn_id":"01a289e4","last_agent_message":"done"}}"#;
    const ABORTED: &str =
        r#"{"type":"event_msg","payload":{"type":"turn_aborted","reason":"interrupted"}}"#;
    const META: &str = r#"{"type":"session_meta","payload":{"id":"01a289e4","cwd":"/work"}}"#;
    const MESSAGE: &str = r#"{"type":"response_item","payload":{"type":"message","role":"user"}}"#;

    #[test]
    fn each_row_the_notion_names_means_its_event() {
        let lines = [STARTED, COUNTED, COMPLETE, ABORTED].join("\n");
        assert_eq!(
            events(&lines),
            vec![
                Event::PromptSubmitted,
                Event::ContextSize(Tokens(20_211)),
                Event::TurnEnded,
                Event::Interrupted,
            ]
        );
    }

    #[test]
    fn a_row_that_means_no_event_is_dropped() {
        let lines = [META, UNCOUNTED, MESSAGE, "not json", ""].join("\n");
        assert_eq!(events(&lines), Vec::<Event>::new());
    }

    #[test]
    fn a_rollout_is_followed_after_its_offset_to_its_last_whole_line() {
        let directory = std::env::temp_dir().join(format!("codex-rollout-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&directory);
        let day = directory.join("2026/12/18");
        std::fs::create_dir_all(&day).expect("a day");
        let path = day.join("rollout-2026-12-18T10-02-31-abc.jsonl");
        let first = format!("{STARTED}\n");
        let second = format!("{COUNTED}\n");
        // The third line is not whole yet.
        std::fs::write(&path, format!("{first}{second}{COMPLETE}")).expect("a rollout");
        let transcripts = directory.to_str().expect("a path");
        let followed = follow(transcripts, "abc", Offset(0)).expect("a follow");
        assert_eq!(
            followed,
            Followed {
                events: vec![Event::PromptSubmitted, Event::ContextSize(Tokens(20_211))],
                offset: Offset((first.len() + second.len()) as i64),
            }
        );
        let _ = std::fs::remove_dir_all(directory);
    }

    #[test]
    fn a_rollout_not_yet_written_is_waited_for() {
        let directory = std::env::temp_dir().join(format!("codex-waited-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&directory);
        std::fs::create_dir_all(&directory).expect("the transcripts");
        let transcripts = directory.to_str().expect("a path").to_owned();
        let writer = {
            let directory = directory.clone();
            std::thread::spawn(move || {
                std::thread::sleep(std::time::Duration::from_millis(200));
                let day = directory.join("2026/12/19");
                std::fs::create_dir_all(&day).expect("a day");
                let path = day.join("rollout-2026-12-19T01-00-00-late.jsonl");
                std::fs::write(&path, "").expect("created, still empty");
                std::thread::sleep(std::time::Duration::from_millis(200));
                std::fs::write(&path, format!("{ABORTED}\n")).expect("written");
            })
        };
        let followed = follow(&transcripts, "late", Offset(0)).expect("a follow");
        assert_eq!(followed.events, vec![Event::Interrupted]);
        writer.join().expect("the writer");
        let _ = std::fs::remove_dir_all(directory);
    }
}
