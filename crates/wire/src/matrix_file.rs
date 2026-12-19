//! The Matrix and the file it is kept in. A session outlives a restart of the
//! Nexus, so the whole Matrix is one archive in the place's state directory:
//! the configuration tool writes the first one, where there is none, and
//! from then on the Nexus alone writes it, whole, at each change. How far
//! each session's rollout was read is written with the next change of
//! anything else.
//!
//! A file of an earlier format is not read: it does not restore as this
//! Matrix, and the Nexus does not start from it. There is no upgrade; the
//! place is given a new file by the configuration tool. The file carries no
//! mark of the type it holds, as the nexus library offers none: an earlier
//! format is told by its failing to restore, not by a digest.

use capsule::signal::Latests;
use codex_harness::matrix::{Configuration, Kept, Resets, Sessions};
use signal::{ByteViewable, Restorable, Signal, Signalizable};
use std::io::Write;
use std::path::{Path, PathBuf};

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

    /// Whether it tells more than `written` does, beyond how far each
    /// session's rollout was read: a Matrix that tells only that is not
    /// written again, so a Follow whose rows changed nothing costs no write.
    /// A Nexus that stops before the next change reads those rows again,
    /// from the offset written, and they change nothing again.
    pub fn changed_beyond_offsets(&self, written: &Matrix) -> bool {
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
                        observed,
                        socket,
                        directory,
                        offset: _,
                        work_id_vector,
                    } = now;
                    observed != &then.observed
                        || socket != &then.socket
                        || directory != &then.directory
                        || work_id_vector != &then.work_id_vector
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
    /// refused, `Unarchived`.
    pub fn read(&self) -> Result<Matrix, MatrixFileError> {
        let bytes = std::fs::read(&self.path).map_err(|error| self.unreachable(error))?;
        Signal::<Matrix>::from(bytes)
            .restore()
            .map_err(|error| MatrixFileError::Unarchived {
                path: self.path.clone(),
                error: error.to_string(),
            })
    }

    /// The Matrix archived whole beside the path, then renamed over it, so a
    /// reader sees the old file or the new and never half of one. The Nexus
    /// alone writes so.
    pub fn write(&self, matrix: &Matrix) -> Result<(), MatrixFileError> {
        let next = self.beside(matrix)?;
        std::fs::rename(&next, &self.path).map_err(|error| self.unreachable(error))
    }

    /// The first Matrix of a place, written only where there is none: archived
    /// whole beside the path, then linked to it, which the file system
    /// refuses where a file is there, `Present`.
    pub fn create(&self, matrix: &Matrix) -> Result<(), MatrixFileError> {
        let next = self.beside(matrix)?;
        let linked = std::fs::hard_link(&next, &self.path);
        let _ = std::fs::remove_file(&next);
        match linked {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
                Err(MatrixFileError::Present {
                    path: self.path.clone(),
                })
            }
            Err(error) => Err(self.unreachable(error)),
        }
    }

    /// The Matrix archived whole and synced in the file beside the path.
    fn beside(&self, matrix: &Matrix) -> Result<PathBuf, MatrixFileError> {
        let archive = matrix
            .signalize()
            .map_err(|error| MatrixFileError::Unarchived {
                path: self.path.clone(),
                error: error.to_string(),
            })?;
        let mut next = self.path.clone().into_os_string();
        next.push(".next");
        let next = PathBuf::from(next);
        let mut file = std::fs::File::create(&next).map_err(|error| self.unreachable(error))?;
        file.write_all(archive.bytes())
            .and_then(|()| file.sync_all())
            .map_err(|error| self.unreachable(error))?;
        Ok(next)
    }

    fn unreachable(&self, error: std::io::Error) -> MatrixFileError {
        MatrixFileError::Unreachable {
            path: self.path.clone(),
            error,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use capsule::signal::{Latest, Milliseconds, Model, ModelId, QuintupleEffort, SextupleEffort};
    use codex_harness::signal::{Observed, Presence, Server, Socket};
    use harness::{Offset, SessionId, State, Tokens, Transcripts, WorkId};
    use loom::{Aspect, Domain, Faculty, ThreadName};

    fn latest(model: Model, id: &str) -> Latest {
        Latest {
            model,
            model_id: ModelId(id.into()),
        }
    }

    /// One Latest for every variant of Model, each at its own effort.
    fn every() -> Vec<Latest> {
        vec![
            latest(Model::Fable(QuintupleEffort::High), "claude-fable-5-2"),
            latest(Model::Opus(QuintupleEffort::Medium), "claude-opus-5-5"),
            latest(Model::Sonnet(QuintupleEffort::Low), "claude-sonnet-5-5"),
            latest(Model::Haiku(QuintupleEffort::Max), "claude-haiku-5-5"),
            latest(Model::Astra(SextupleEffort::Medium), "gpt-6.3-astra"),
            latest(Model::Sol(SextupleEffort::Ultra), "gpt-6.2-sol"),
            latest(Model::Luna(QuintupleEffort::ExtraHigh), "gpt-6-luna"),
            latest(Model::Terra(SextupleEffort::High), "gpt-6.1"),
        ]
    }

    fn matrix(latests: Vec<Latest>) -> Matrix {
        Matrix::of(Configuration {
            server: Server {
                socket: Socket("/example/run/codex.sock".into()),
                milliseconds: Milliseconds(60_000),
            },
            transcripts: Transcripts("/example/codex/sessions".into()),
            latests: Latests(latests),
            milliseconds: Milliseconds(60_000),
        })
    }

    fn kept() -> Kept {
        Kept {
            observed: Observed {
                session_id: SessionId("019b2f6e".into()),
                thread_name: ThreadName {
                    domain: Domain("Capsule".into()),
                    aspect: Aspect::Somatic(Faculty("Code".into())),
                },
                model: Model::Astra(SextupleEffort::Medium),
                state: State::Dry,
                tokens: Tokens(48_210),
                presence: Presence::Up,
            },
            socket: Socket("/example/run/codex.sock".into()),
            directory: capsule::signal::Directory("/home/li/primary".into()),
            offset: Offset(1024),
            work_id_vector: vec![WorkId("b1".into())],
        }
    }

    fn directory(label: &str) -> PathBuf {
        let path =
            std::env::temp_dir().join(format!("codex-matrix-{label}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path).expect("a directory");
        path
    }

    #[test]
    fn the_matrix_written_is_the_matrix_read_with_its_sessions_and_its_resets() {
        let directory = directory("round");
        let file = MatrixFile::in_state(&directory);
        let mut held = matrix(every());
        held.sessions.0.push(kept());
        held.resets.0.push(SessionId("019b2f6e".into()));
        file.write(&held).expect("written");
        assert_eq!(file.read().expect("read"), held);
        assert!(!directory
            .join(format!("{}.next", crate::MATRIX_FILE_NAME))
            .exists());
        let _ = std::fs::remove_dir_all(directory);
    }

    #[test]
    fn a_first_matrix_is_created_only_where_there_is_none() {
        let directory = directory("create");
        let file = MatrixFile::in_state(&directory);
        let first = matrix(every());
        file.create(&first).expect("created");
        assert_eq!(file.read().expect("read"), first);
        // A file is there: it is not written over, whatever is offered.
        let second = matrix(Vec::new());
        assert!(matches!(
            file.create(&second),
            Err(MatrixFileError::Present { .. })
        ));
        assert_eq!(file.read().expect("read"), first);
        assert!(!directory
            .join(format!("{}.next", crate::MATRIX_FILE_NAME))
            .exists());
        let _ = std::fs::remove_dir_all(directory);
    }

    #[test]
    fn a_matrix_that_moved_only_its_offsets_is_not_changed_beyond_them() {
        let mut written = matrix(every());
        written.sessions.0.push(kept());
        let mut held = written.clone();
        held.sessions.0[0].offset = Offset(4096);
        assert!(!held.changed_beyond_offsets(&written));
        let mut worked = held.clone();
        worked.sessions.0[0]
            .work_id_vector
            .push(WorkId("b2".into()));
        assert!(worked.changed_beyond_offsets(&written));
        let mut counted = held.clone();
        counted.sessions.0[0].observed.tokens = Tokens(60_000);
        assert!(counted.changed_beyond_offsets(&written));
        let mut flowing = held.clone();
        flowing.sessions.0[0].observed.state = State::Flowing(harness::Flow::Working);
        assert!(flowing.changed_beyond_offsets(&written));
        let mut down = held.clone();
        down.sessions.0[0].observed.presence = Presence::Down;
        assert!(down.changed_beyond_offsets(&written));
        let mut moved = held.clone();
        moved.sessions.0[0].socket = Socket("/example/run/other.sock".into());
        assert!(moved.changed_beyond_offsets(&written));
        let mut waiting = held.clone();
        waiting.resets.0.push(SessionId("other".into()));
        assert!(waiting.changed_beyond_offsets(&written));
        let mut configured = held.clone();
        configured.configuration.server.milliseconds = Milliseconds(5_000);
        assert!(configured.changed_beyond_offsets(&written));
        let mut timed = held.clone();
        timed.configuration.milliseconds = Milliseconds(5_000);
        assert!(timed.changed_beyond_offsets(&written));
        assert!(matrix(every()).changed_beyond_offsets(&written));
    }

    #[test]
    fn what_is_not_a_matrix_is_not_read() {
        let directory = directory("garbage");
        let file = MatrixFile::in_state(&directory);
        assert!(matches!(
            file.read(),
            Err(MatrixFileError::Unreachable { .. })
        ));
        std::fs::write(directory.join(crate::MATRIX_FILE_NAME), b"nothing").expect("written");
        assert!(matches!(
            file.read(),
            Err(MatrixFileError::Unarchived { .. })
        ));
        let _ = std::fs::remove_dir_all(directory);
    }

    #[test]
    fn a_variant_written_twice_in_a_configuration_keeps_the_last() {
        let held = matrix(vec![
            latest(Model::Sol(SextupleEffort::Low), "gpt-6.2-sol"),
            latest(Model::Luna(QuintupleEffort::Low), "gpt-6-luna"),
            latest(Model::Sol(SextupleEffort::High), "gpt-6.3-sol"),
        ]);
        assert_eq!(held.configuration.latests.0.len(), 2);
        assert_eq!(
            held.configuration
                .latests
                .model_id_of_model_variant(&Model::Sol(SextupleEffort::Medium)),
            Some(&ModelId("gpt-6.3-sol".into()))
        );
    }

    /// The Matrix as the 1.1 file kept it: its Server a bare socket, its
    /// Latests a list of its own, no Follow time, and each session kept on
    /// its Server. Written here only to show it is not read.
    mod earlier {
        use capsule::signal::{Directory, Latest};
        use codex_harness::signal::Observed;
        use harness::{Offset, SessionId, Transcripts, WorkId};

        #[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
        pub struct Server(pub String);

        #[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
        pub struct Configuration {
            pub server: Server,
            pub transcripts: Transcripts,
            pub latest_vector: Vec<Latest>,
        }

        #[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
        pub struct Kept {
            pub observed: Observed,
            pub server: Server,
            pub directory: Directory,
            pub offset: Offset,
            pub work_id_vector: Vec<WorkId>,
        }

        #[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
        pub struct Matrix {
            pub configuration: Configuration,
            pub sessions: Vec<Kept>,
            pub resets: Vec<SessionId>,
        }
    }

    #[test]
    fn a_file_of_an_earlier_format_is_refused_and_left_as_it_is() {
        for sessions in [0, 1, 3] {
            let directory = directory(&format!("earlier-{sessions}"));
            let file = MatrixFile::in_state(&directory);
            let kept = kept();
            let old = earlier::Matrix {
                configuration: earlier::Configuration {
                    server: earlier::Server("/example/run/codex.sock".into()),
                    transcripts: Transcripts("/example/codex/sessions".into()),
                    latest_vector: every(),
                },
                sessions: (0..sessions)
                    .map(|_| earlier::Kept {
                        observed: kept.observed.clone(),
                        server: earlier::Server("/example/run/codex.sock".into()),
                        directory: kept.directory.clone(),
                        offset: kept.offset,
                        work_id_vector: kept.work_id_vector.clone(),
                    })
                    .collect(),
                resets: vec![SessionId("019b2f6e".into())],
            };
            let archive = old.signalize().expect("archived");
            let path = directory.join(crate::MATRIX_FILE_NAME);
            std::fs::write(&path, archive.bytes()).expect("written");
            assert!(
                matches!(file.read(), Err(MatrixFileError::Unarchived { .. })),
                "{sessions}"
            );
            assert_eq!(std::fs::read(&path).expect("read"), archive.bytes());
            let _ = std::fs::remove_dir_all(directory);
        }
    }
}
