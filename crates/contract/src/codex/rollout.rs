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
//! name ends in the session's id. Once found, its path is remembered until
//! Codex lets the session's thread go, unloaded or archived, and every later
//! Follow of the session watches that file alone. While it is not found, what is watched is what it can be
//! created in: the transcripts and every year, month and day under them, the
//! newest and the older, so a rollout created under any day is seen.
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

/// How Codex lays its rollouts out under the transcripts, words of its own
/// interface written once, here: a directory for each of the year, the month
/// and the day, and in the day's, `rollout-<timestamp>-<thread id>.jsonl`.
/// How many directories below the transcripts a rollout lies: the year, the
/// month and the day.
const DEPTH: usize = 3;
/// How a rollout's name begins.
const ROLLOUT_HEAD: &str = "rollout-";
/// How a rollout's name ends, after its thread's id.
const ROLLOUT_TAIL: &str = ".jsonl";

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

/// The rollouts found, each by the transcripts it lies under and the session
/// it is of, until Codex lets the session's thread go.
fn remembered() -> MutexGuard<'static, HashMap<(String, String), PathBuf>> {
    static REMEMBERED: OnceLock<Mutex<HashMap<(String, String), PathBuf>>> = OnceLock::new();
    REMEMBERED
        .get_or_init(Default::default)
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
}

/// No rollout of the session remembered any more, under any transcripts:
/// Codex let its thread go, unloaded or archived. A later Follow of it finds
/// its rollout again.
pub fn forget(session: &str) {
    remembered().retain(|(_, remembered), _| remembered != session);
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
    let ending = format!("-{session}{ROLLOUT_TAIL}");
    tree(transcripts, DEPTH)
        .into_iter()
        .filter_map(|directory| std::fs::read_dir(directory).ok())
        .flatten()
        .flatten()
        .find(|entry| {
            entry
                .file_name()
                .to_str()
                .is_some_and(|name| name.starts_with(ROLLOUT_HEAD) && name.ends_with(&ending))
        })
        .map(|entry| entry.path())
}

/// What a rollout not yet written can be created in: the transcripts, and
/// every year, month and day under them that exists, the newest and the
/// older (a year or a month is watched for the day created in it); or, where
/// the transcripts are not there yet, the nearest directory above them that
/// is.
fn creatable(transcripts: &Path) -> io::Result<Vec<PathBuf>> {
    if !transcripts.is_dir() {
        return transcripts
            .ancestors()
            .find(|ancestor| ancestor.is_dir())
            .map(|nearest| vec![nearest.to_path_buf()])
            .ok_or_else(|| io::ErrorKind::NotFound.into());
    }
    Ok(tree(transcripts, DEPTH))
}

/// What is watched for one wait: a watch of its own, made anew for each
/// wait, so what woke the last one is never read; it is dropped with it.
fn watching(watched: &[PathBuf], flags: inotify::WatchFlags) -> io::Result<OwnedFd> {
    let watching = inotify::init(inotify::CreateFlags::CLOEXEC)?;
    for path in watched {
        inotify::add_watch(&watching, path, flags)?;
    }
    Ok(watching)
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
    loop {
        // Watched before it is looked for, so what is created between the
        // two is not missed.
        let watching = watching(
            &creatable(root)?,
            inotify::WatchFlags::CREATE | inotify::WatchFlags::MOVED_TO,
        )?;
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
    let watched = [path.to_path_buf()];
    loop {
        // Watched before it is measured, as the directories are.
        let watching = watching(&watched, inotify::WatchFlags::MODIFY)?;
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
