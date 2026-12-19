//! A session's rollout: the file Codex writes one JSON row to a line of, from
//! its beginning to the session's end, under the transcripts as
//! `YYYY/MM/DD/rollout-<timestamp>-<thread id>.jsonl`.
//!
//! A Follow finds the rollout, waits on the kernel until it is longer than the
//! offset read so far, reads to the last whole line, reads each row by its
//! `payload.type` into a row type of this module's own, tells the events the
//! rows mean, and drops the rows.
//!
//! A rollout is found one way: the transcripts are walked for the file whose
//! name ends in the session's id. Once found, its path is remembered for the
//! translator's life, and every later Follow of the session watches that
//! file alone. While it is not found, what is watched is what it can be
//! created in: the transcripts and their newest year, month and day.
//!
//! A Follow waits for as long as its time, and no longer: the time passing
//! with no growth ends it Quiet. Each wait is also a wait on the breaking of
//! the connection that holds the session's thread: where it breaks first,
//! the wait is dropped and the Follow ends with nothing told.

use harness::{Event, Failure, Offset, Tokens};
use rustix::event::{poll, PollFd, PollFlags, Timespec};
use rustix::fs::inotify;
use serde::Deserialize;
use std::collections::HashMap;
use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom};
use std::os::fd::{BorrowedFd, OwnedFd};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};
use std::time::{Duration, Instant};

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

/// How a Follow ended.
#[derive(Debug, PartialEq, Eq)]
pub enum Watched {
    /// The rollout grew by whole lines: what they tell.
    Grown(Followed),
    /// Its time passed with no growth.
    Quiet,
    /// The connection that holds the session's thread broke while it waited.
    Broken,
}

/// How a wait ended without growth.
enum Unwatched {
    Quiet,
    Broken,
}

impl From<Unwatched> for Watched {
    fn from(unwatched: Unwatched) -> Self {
        match unwatched {
            Unwatched::Quiet => Watched::Quiet,
            Unwatched::Broken => Watched::Broken,
        }
    }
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
    TaskComplete {
        #[serde(default)]
        error: Option<Fault>,
    },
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

/// The error a `task_complete` row carries when its turn failed.
#[derive(Deserialize)]
struct Fault {
    message: String,
}

impl Row {
    /// The row a line is, or none for a line that is no row of a rollout.
    fn read(line: &str) -> Option<Self> {
        serde_json::from_str(line).ok()
    }

    /// The event the row means, if it means one. A turn that completed
    /// carrying an error failed, and its failure is the turn's end.
    fn event(self) -> Option<Event> {
        match self.payload {
            Payload::TaskStarted {} => Some(Event::PromptSubmitted),
            Payload::TokenCount {
                info: Some(counted),
            } => Some(Event::ContextSize(Tokens(
                counted.last_token_usage.input_tokens,
            ))),
            Payload::TaskComplete { error: None } => Some(Event::TurnEnded),
            Payload::TaskComplete { error: Some(fault) } => {
                Some(Event::Failed(Failure(fault.message)))
            }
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

/// The rollouts found, for the translator's life: each by the transcripts it
/// lies under and the session it is of.
fn remembered() -> MutexGuard<'static, HashMap<(String, String), PathBuf>> {
    static REMEMBERED: OnceLock<Mutex<HashMap<(String, String), PathBuf>>> = OnceLock::new();
    REMEMBERED
        .get_or_init(Default::default)
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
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
/// transcripts whose name ends in the session's id. The one way a rollout is
/// found.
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

/// The directory under `parent` whose name sorts last: the newest year, month
/// or day, as Codex names them.
fn newest(parent: &Path) -> Option<PathBuf> {
    std::fs::read_dir(parent)
        .ok()?
        .flatten()
        .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()))
        .max_by_key(|entry| entry.file_name())
        .map(|entry| entry.path())
}

/// What a rollout not yet written can be created in: the transcripts, and
/// their newest year, month and day as far as they exist; or, where the
/// transcripts are not there yet, the nearest directory above them that is.
fn creatable(transcripts: &Path) -> io::Result<Vec<PathBuf>> {
    if !transcripts.is_dir() {
        return transcripts
            .ancestors()
            .find(|ancestor| ancestor.is_dir())
            .map(|nearest| vec![nearest.to_path_buf()])
            .ok_or_else(|| io::ErrorKind::NotFound.into());
    }
    let mut directories = vec![transcripts.to_path_buf()];
    while directories.len() <= DEPTH {
        let Some(next) = directories.last().and_then(|last| newest(last)) else {
            break;
        };
        directories.push(next);
    }
    Ok(directories)
}

/// Blocks until the kernel says something happened under what is watched,
/// the connection holding the session's thread broke (the read end of its
/// pipe hangs up), or the deadline passed.
fn wait(
    watching: &OwnedFd,
    breaking: Option<BorrowedFd<'_>>,
    deadline: Instant,
) -> io::Result<Result<(), Unwatched>> {
    let left = deadline.saturating_duration_since(Instant::now());
    if left.is_zero() {
        return Ok(Err(Unwatched::Quiet));
    }
    let timeout = Timespec::try_from(left).map_err(|_| io::ErrorKind::InvalidInput)?;
    let mut polled = vec![PollFd::new(watching, PollFlags::IN)];
    polled.extend(breaking.map(|breaking| PollFd::from_borrowed_fd(breaking, PollFlags::IN)));
    if poll(&mut polled, Some(&timeout))? == 0 {
        return Ok(Err(Unwatched::Quiet));
    }
    if polled[1..]
        .iter()
        .any(|breaking| !breaking.revents().is_empty())
    {
        return Ok(Err(Unwatched::Broken));
    }
    let mut events = [0u8; 4096];
    rustix::io::read(watching, &mut events)?;
    Ok(Ok(()))
}

/// The rollout of the session: the one remembered, or the one found and
/// remembered from now, waited for until it exists, the deadline passes or
/// the connection breaks.
fn rollout(
    transcripts: &str,
    session: &str,
    breaking: Option<BorrowedFd<'_>>,
    deadline: Instant,
) -> io::Result<Result<PathBuf, Unwatched>> {
    let key = (transcripts.to_owned(), session.to_owned());
    if let Some(path) = remembered().get(&key) {
        return Ok(Ok(path.clone()));
    }
    let root = Path::new(transcripts);
    let watching = inotify::init(inotify::CreateFlags::CLOEXEC)?;
    loop {
        // Watched before it is looked for, so what is created between the
        // two is not missed.
        for directory in creatable(root)? {
            inotify::add_watch(
                &watching,
                &directory,
                inotify::WatchFlags::CREATE | inotify::WatchFlags::MOVED_TO,
            )?;
        }
        if let Some(path) = found(root, session) {
            remembered().insert(key, path.clone());
            return Ok(Ok(path));
        }
        if let Err(unwatched) = wait(&watching, breaking, deadline)? {
            return Ok(Err(unwatched));
        }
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

/// What the rollout tells after the offset, waiting, with that file alone
/// watched, until it is longer than the offset by a whole line, the deadline
/// passes or the connection breaks. What it holds already is told though
/// the connection broke.
fn grown(
    path: &Path,
    offset: Offset,
    breaking: Option<BorrowedFd<'_>>,
    deadline: Instant,
) -> io::Result<Watched> {
    let watching = inotify::init(inotify::CreateFlags::CLOEXEC)?;
    loop {
        // Watched before it is measured, as the directories are.
        inotify::add_watch(&watching, path, inotify::WatchFlags::MODIFY)?;
        if let Some(lines) = whole_lines(path, offset.0)? {
            let read = i64::try_from(lines.len()).unwrap_or(i64::MAX);
            return Ok(Watched::Grown(Followed {
                events: events(&String::from_utf8_lossy(&lines)),
                offset: Offset(offset.0.saturating_add(read)),
            }));
        }
        if let Err(unwatched) = wait(&watching, breaking, deadline)? {
            return Ok(unwatched.into());
        }
    }
}

/// What the session's rollout tells after the offset, waiting for the rollout
/// to exist and to be longer than the offset by a whole line, for `time` at
/// most: the time passing with no growth is Quiet, and `breaking`, the read
/// end of the pipe of the connection that holds the session's thread,
/// hanging up while it waits is Broken. A remembered rollout that can no
/// longer be read is forgotten, to be found again by the next Follow.
pub fn follow(
    transcripts: &str,
    session: &str,
    offset: Offset,
    time: Duration,
    breaking: Option<BorrowedFd<'_>>,
) -> io::Result<Watched> {
    let deadline = Instant::now() + time;
    let path = match rollout(transcripts, session, breaking, deadline)? {
        Ok(path) => path,
        Err(unwatched) => return Ok(unwatched.into()),
    };
    let followed = grown(&path, offset, breaking, deadline);
    if followed.is_err() {
        remembered().remove(&(transcripts.to_owned(), session.to_owned()));
    }
    followed
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Longer than any test waits for a rollout that does grow.
    const LONG: Duration = Duration::from_secs(10);

    /// What a Follow that grew told: its events.
    fn told(watched: Watched) -> Option<Vec<Event>> {
        match watched {
            Watched::Grown(followed) => Some(followed.events),
            _ => None,
        }
    }

    const STARTED: &str = r#"{"timestamp":"2026-12-18T16:02:31.854Z","ordinal":1,"type":"event_msg","payload":{"type":"task_started","turn_id":"01a289e4","root_turn_id":"01a289e4"}}"#;
    const COUNTED: &str = r#"{"timestamp":"2026-12-18T16:02:36.932Z","ordinal":21,"type":"event_msg","payload":{"type":"token_count","info":{"total_token_usage":{"input_tokens":35460},"last_token_usage":{"input_tokens":20211,"output_tokens":280},"model_context_window":475000},"rate_limits":null}}"#;
    const UNCOUNTED: &str = r#"{"type":"event_msg","payload":{"type":"token_count","info":null}}"#;
    const COMPLETE: &str = r#"{"type":"event_msg","payload":{"type":"task_complete","turn_id":"01a289e4","last_agent_message":"done"}}"#;
    const FAILED: &str = r#"{"type":"event_msg","payload":{"type":"task_complete","turn_id":"01a289e4","last_agent_message":null,"error":{"message":"stream disconnected before completion","codex_error_info":null}}}"#;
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
    fn a_turn_that_completed_carrying_an_error_failed_with_its_message() {
        assert_eq!(
            events(&[STARTED, FAILED].join("\n")),
            vec![
                Event::PromptSubmitted,
                Event::Failed(Failure("stream disconnected before completion".into())),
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
        let followed = follow(transcripts, "abc", Offset(0), LONG, None).expect("a follow");
        assert_eq!(
            followed,
            Watched::Grown(Followed {
                events: vec![Event::PromptSubmitted, Event::ContextSize(Tokens(20_211))],
                offset: Offset((first.len() + second.len()) as i64),
            })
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
        let followed = follow(&transcripts, "late", Offset(0), LONG, None).expect("a follow");
        assert_eq!(told(followed), Some(vec![Event::Interrupted]));
        writer.join().expect("the writer");
        let _ = std::fs::remove_dir_all(directory);
    }

    /// A Follow waited on in a thread of its own, ended by closing the write
    /// end of the pipe it waits on, as a connection that breaks does; it
    /// tells nothing.
    fn ended_by_its_breaking(transcripts: String, session: &'static str) {
        let (breaking, unbroken) = std::io::pipe().expect("a pipe");
        let (told, answered) = std::sync::mpsc::channel();
        let follower = std::thread::spawn(move || {
            use std::os::fd::AsFd;
            let followed = follow(
                &transcripts,
                session,
                Offset(0),
                LONG,
                Some(breaking.as_fd()),
            );
            told.send(followed.expect("a follow")).expect("told");
        });
        drop(unbroken);
        assert_eq!(answered.recv().expect("an answer"), Watched::Broken);
        follower.join().expect("the follower");
    }

    #[test]
    fn a_follow_of_a_rollout_that_does_not_grow_ends_when_its_connection_breaks() {
        let directory = std::env::temp_dir().join(format!("codex-ended-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&directory);
        let day = directory.join("2026/12/19");
        std::fs::create_dir_all(&day).expect("a day");
        std::fs::write(day.join("rollout-2026-12-19T01-00-00-still.jsonl"), "")
            .expect("a rollout that is not written again");
        ended_by_its_breaking(directory.to_str().expect("a path").to_owned(), "still");
        let _ = std::fs::remove_dir_all(directory);
    }

    #[test]
    fn a_follow_of_a_rollout_that_never_comes_ends_when_its_connection_breaks() {
        let directory = std::env::temp_dir().join(format!("codex-never-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&directory);
        std::fs::create_dir_all(directory.join("2026/12/19")).expect("a day");
        ended_by_its_breaking(directory.to_str().expect("a path").to_owned(), "never");
        let _ = std::fs::remove_dir_all(directory);
    }

    #[test]
    fn what_the_rollout_holds_is_told_though_its_connection_broke() {
        let directory = std::env::temp_dir().join(format!("codex-told-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&directory);
        let day = directory.join("2026/12/19");
        std::fs::create_dir_all(&day).expect("a day");
        std::fs::write(
            day.join("rollout-2026-12-19T01-00-00-told.jsonl"),
            format!("{COMPLETE}\n"),
        )
        .expect("a rollout");
        let (breaking, unbroken) = std::io::pipe().expect("a pipe");
        drop(unbroken);
        use std::os::fd::AsFd;
        let followed = follow(
            directory.to_str().expect("a path"),
            "told",
            Offset(0),
            LONG,
            Some(breaking.as_fd()),
        )
        .expect("a follow");
        assert_eq!(told(followed), Some(vec![Event::TurnEnded]));
        let _ = std::fs::remove_dir_all(directory);
    }

    #[test]
    fn a_rollout_once_found_is_remembered_and_not_looked_for_again() {
        let directory =
            std::env::temp_dir().join(format!("codex-remembered-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&directory);
        let first_day = directory.join("2026/12/19");
        std::fs::create_dir_all(&first_day).expect("a day");
        let started = format!("{STARTED}\n");
        std::fs::write(
            first_day.join("rollout-2026-12-19T01-00-00-kept.jsonl"),
            &started,
        )
        .expect("a rollout");
        let transcripts = directory.to_str().expect("a path");
        let followed = follow(transcripts, "kept", Offset(0), LONG, None).expect("a follow");
        assert_eq!(told(followed), Some(vec![Event::PromptSubmitted]));
        let path = first_day.join("rollout-2026-12-19T01-00-00-kept.jsonl");
        assert_eq!(
            remembered().get(&(transcripts.to_owned(), "kept".to_owned())),
            Some(&path)
        );
        // A second file of the same id, which a search could find, is never
        // looked at: the rollout remembered is the one followed.
        let second_day = directory.join("2026/12/18");
        std::fs::create_dir_all(&second_day).expect("a day");
        std::fs::write(
            second_day.join("rollout-2026-12-18T01-00-00-kept.jsonl"),
            format!("{ABORTED}\n{ABORTED}\n"),
        )
        .expect("a stray");
        std::fs::write(&path, format!("{started}{COMPLETE}\n")).expect("grown");
        let followed = follow(
            transcripts,
            "kept",
            Offset(started.len() as i64),
            LONG,
            None,
        )
        .expect("a follow");
        assert_eq!(told(followed), Some(vec![Event::TurnEnded]));
        let _ = std::fs::remove_dir_all(directory);
    }

    /// A Follow given a short time, on a rollout that does not grow within
    /// it: it ends Quiet, not much later than its time.
    fn quiet_within_its_time(transcripts: &str, session: &str) {
        let time = Duration::from_millis(200);
        let began = Instant::now();
        let followed = follow(transcripts, session, Offset(0), time, None).expect("a follow");
        assert_eq!(followed, Watched::Quiet);
        let waited = began.elapsed();
        assert!(waited >= time, "{waited:?}");
        assert!(waited < LONG, "{waited:?}");
    }

    #[test]
    fn a_follow_of_a_rollout_that_does_not_grow_ends_quiet_when_its_time_passes() {
        let directory = std::env::temp_dir().join(format!("codex-quiet-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&directory);
        let day = directory.join("2026/12/19");
        std::fs::create_dir_all(&day).expect("a day");
        let path = day.join("rollout-2026-12-19T01-00-00-hush.jsonl");
        // Written to, but with no whole line: no growth a Follow tells.
        std::fs::write(&path, COMPLETE).expect("a rollout with a line not yet whole");
        quiet_within_its_time(directory.to_str().expect("a path"), "hush");
        let _ = std::fs::remove_dir_all(directory);
    }

    #[test]
    fn a_follow_of_a_rollout_that_never_comes_ends_quiet_when_its_time_passes() {
        let directory =
            std::env::temp_dir().join(format!("codex-quiet-never-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&directory);
        std::fs::create_dir_all(directory.join("2026/12/19")).expect("a day");
        quiet_within_its_time(directory.to_str().expect("a path"), "nobody");
        let _ = std::fs::remove_dir_all(directory);
    }
}
