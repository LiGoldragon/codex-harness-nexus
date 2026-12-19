//! The Matrix and the file it is kept in. A session outlives a restart of the
//! Nexus, so the whole Matrix is one archive in the place's state directory:
//! the configuration tool writes the first one, where there is none, and
//! from then on the Nexus alone writes it, whole, at each change. Each
//! stages its bytes in a file of its own beside it, named by the
//! temporary-file library as it makes it, so neither touches the other's. A row
//! of a rollout writes no file: each session's state, tokens, work in flight
//! and offset are written with the next change that cannot be read again,
//! and a Nexus that starts from the file reads the rows after the offset
//! written again.
//!
//! A file of an earlier format is not read: it does not restore as this
//! Matrix, and the Nexus does not start from it. There is no upgrade; the
//! place is given a new file by the configuration tool. The file carries no
//! mark of the type it holds, as the nexus library offers none: an earlier
//! format is told by its failing to restore, not by a digest.
//!
//! A Matrix whose Follow time or Server time is zero or less is neither read
//! nor created: the Nexus does not start from it, and the configuration tool
//! writes nothing. The rule is written once, for both times
//! (`codex_harness::KeptTime`).

use capsule::signal::{Latests, Milliseconds};
use codex_harness::matrix::{Configuration, Kept, Resets, Sessions};
use codex_harness::signal::Observed;
use codex_harness::{Time, Timed};
use signal::{ByteViewable, Restorable, Signal, Signalizable};
use std::io::Write;
use std::path::{Path, PathBuf};
use tempfile::NamedTempFile;

/// What the Nexus holds: its configuration, the sessions it keeps and the
/// sessions whose harness reset waits for their next Rested.
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct Matrix {
    pub configuration: Configuration,
    pub sessions: Sessions,
    pub resets: Resets,
}

impl Matrix {
    /// A Matrix that keeps no session. Its Latests are folded in the order
    /// written by the Capsule's replacement, so it holds one for a model's
    /// variant at most, the last.
    pub fn of(configuration: Configuration) -> Self {
        let latests = configuration
            .latests
            .0
            .iter()
            .cloned()
            .fold(Latests(Vec::new()), |held, latest| {
                held.with_latest_replacing_model_variant(latest)
            });
        Self {
            configuration: Configuration {
                latests,
                ..configuration
            },
            sessions: Sessions(Vec::new()),
            resets: Resets(Vec::new()),
        }
    }

    /// Whether it tells more than `written` does beyond what its rows tell:
    /// a session kept or kept no more, its harness up or down, its socket,
    /// its directory, a reset kept or done, a Configure. What cannot be read
    /// again is written; a row (a session's state, its tokens, its work in
    /// flight, how far its rollout was read) moves the Matrix in memory
    /// alone. The file is written whole, so the rows it holds and the offset
    /// they were read to agree: a Nexus that starts from it reads each
    /// session's rows after that offset again and comes to the same state.
    pub fn changed_beyond_rows(&self, written: &Matrix) -> bool {
        self.configuration != written.configuration
            || self.resets != written.resets
            || self.sessions.0.len() != written.sessions.0.len()
            || self
                .sessions
                .0
                .iter()
                .zip(&written.sessions.0)
                .any(|(now, then)| {
                    let Kept {
                        observed:
                            Observed {
                                session_id,
                                thread_name,
                                model,
                                state: _,
                                tokens: _,
                                presence,
                            },
                        socket,
                        directory,
                        offset: _,
                        work_id_vector: _,
                    } = now;
                    session_id != &then.observed.session_id
                        || thread_name != &then.observed.thread_name
                        || model != &then.observed.model
                        || presence != &then.observed.presence
                        || socket != &then.socket
                        || directory != &then.directory
                })
    }
}

/// Why the Matrix file could not be read or written.
#[derive(Debug)]
pub enum MatrixFileError {
    /// The file could not be read or written.
    Unreachable {
        path: PathBuf,
        error: std::io::Error,
    },
    /// The file is not an archive of this Matrix: not a Matrix, or one of an
    /// earlier format.
    Unarchived { path: PathBuf, error: String },
    /// A file is there already, and only the Nexus writes over it.
    Present { path: PathBuf },
    /// The configuration's Follow time or Server time is zero or less, which
    /// is not kept.
    TimeNotKept {
        path: PathBuf,
        time: Time,
        milliseconds: Milliseconds,
    },
}

impl std::fmt::Display for MatrixFileError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Unreachable { path, error } => write!(formatter, "{}: {error}", path.display()),
            Self::Unarchived { path, error } => write!(
                formatter,
                "{}: not a Matrix of this format (an earlier one is not read): {error}",
                path.display()
            ),
            Self::Present { path } => write!(
                formatter,
                "{}: a Matrix file is there already; only the Nexus writes over it",
                path.display()
            ),
            Self::TimeNotKept {
                path,
                time,
                milliseconds,
            } => write!(
                formatter,
                "{}: the {time} {} is zero or less, and a time is kept only above zero",
                path.display(),
                milliseconds.0
            ),
        }
    }
}

impl std::error::Error for MatrixFileError {}

/// The Matrix file at one path.
pub struct MatrixFile {
    path: PathBuf,
}

impl MatrixFile {
    /// The file at `path`, whatever it is called.
    pub fn at(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }

    /// The file of a place, in its state directory.
    pub fn in_state(state: &Path) -> Self {
        Self::at(state.join(crate::MATRIX_FILE_NAME))
    }

    /// The archive at the path, restored; a file of an earlier format is
    /// refused, `Unarchived`, and one whose Follow time or Server time is
    /// zero or less, `TimeNotKept`.
    pub fn read(&self) -> Result<Matrix, MatrixFileError> {
        let bytes = std::fs::read(&self.path).map_err(|error| self.unreachable(error))?;
        let matrix = Signal::<Matrix>::from(bytes).restore().map_err(|error| {
            MatrixFileError::Unarchived {
                path: self.path.clone(),
                error: error.to_string(),
            }
        })?;
        self.times_kept(&matrix)?;
        Ok(matrix)
    }

    /// The Matrix's Follow time and Server time, where each is kept: above
    /// zero.
    fn times_kept(&self, matrix: &Matrix) -> Result<(), MatrixFileError> {
        match matrix.configuration.unkept_time() {
            None => Ok(()),
            Some((time, milliseconds)) => Err(MatrixFileError::TimeNotKept {
                path: self.path.clone(),
                time,
                milliseconds,
            }),
        }
    }

    /// The Matrix archived whole beside the path, then renamed over it, so a
    /// reader sees the old file or the new and never half of one. The Nexus
    /// alone writes so, staging in a file of its own, named by the
    /// temporary-file library.
    pub fn write(&self, matrix: &Matrix) -> Result<(), MatrixFileError> {
        self.archived_beside(matrix)?
            .persist(&self.path)
            .map(|_| ())
            .map_err(|persisting| self.unreachable(persisting.error))
    }

    /// The first Matrix of a place, written only where there is none. A file
    /// there is found first, `Present`, and nothing is written; a Follow time
    /// or a Server time of zero or less is refused, `TimeNotKept`, and nothing
    /// is written. The Matrix is archived whole in a file of this writer's own
    /// beside the path, named by the temporary-file library, so a Nexus
    /// writing at the same time loses nothing; then it is linked to the path,
    /// which the file system refuses where a file came there meanwhile,
    /// `Present`; the file of its own is removed where it does not become
    /// the file.
    pub fn create(&self, matrix: &Matrix) -> Result<(), MatrixFileError> {
        self.times_kept(matrix)?;
        self.absent()?;
        match self.archived_beside(matrix)?.persist_noclobber(&self.path) {
            Ok(_) => Ok(()),
            Err(persisting) if persisting.error.kind() == std::io::ErrorKind::AlreadyExists => {
                Err(MatrixFileError::Present {
                    path: self.path.clone(),
                })
            }
            Err(persisting) => Err(self.unreachable(persisting.error)),
        }
    }

    /// Nothing at the path, of any kind: a file there, or anything else, is
    /// `Present`.
    fn absent(&self) -> Result<(), MatrixFileError> {
        match std::fs::symlink_metadata(&self.path) {
            Ok(_) => Err(MatrixFileError::Present {
                path: self.path.clone(),
            }),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(error) => Err(self.unreachable(error)),
        }
    }

    /// The Matrix archived whole, and kept on disk, in a file of its own in
    /// the directory of the path, which becomes the file. The file's name is
    /// the temporary-file library's, made only where nothing has it, so two
    /// writers never share one; it is removed where it does not become the
    /// file.
    fn archived_beside(&self, matrix: &Matrix) -> Result<NamedTempFile, MatrixFileError> {
        let archive = matrix
            .signalize()
            .map_err(|error| MatrixFileError::Unarchived {
                path: self.path.clone(),
                error: error.to_string(),
            })?;
        // A path of a file has a directory, empty where it is relative to
        // the working one; only a root or an empty path has none.
        let directory = self
            .path
            .parent()
            .ok_or_else(|| self.unreachable(std::io::ErrorKind::InvalidInput.into()))?;
        let mut staged =
            NamedTempFile::new_in(directory).map_err(|error| self.unreachable(error))?;
        staged
            .write_all(archive.bytes())
            .and_then(|()| staged.as_file().sync_all())
            .map_err(|error| self.unreachable(error))?;
        Ok(staged)
    }

    fn unreachable(&self, error: std::io::Error) -> MatrixFileError {
        MatrixFileError::Unreachable {
            path: self.path.clone(),
            error,
        }
    }
}
