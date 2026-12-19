//! The Matrix and the file it is kept in. A session outlives a restart of the
//! Nexus, so the whole Matrix is one archive in the place's state directory:
//! the translator's tool writes its configuration, and the Nexus reads it
//! when it starts and rewrites it whole before each answer that changed it.

use capsule::signal::{Latest, Model, ModelId};
use codex_harness::matrix::{Configuration, Resets, Sessions};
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
    /// A Matrix that keeps no session.
    pub fn of(configuration: Configuration) -> Self {
        Self {
            configuration,
            sessions: Sessions(Vec::new()),
            resets: Resets(Vec::new()),
        }
    }

    /// The Models this configuration names no Latest for. The Nexus starts
    /// only from a configuration that names none.
    pub fn missing(&self) -> Vec<Model> {
        capsule::EVERY_MODEL
            .iter()
            .filter(|model| self.latest(model).is_none())
            .cloned()
            .collect()
    }

    fn latest(&self, model: &Model) -> Option<&Latest> {
        self.configuration
            .latest_vector
            .iter()
            .rev()
            .find(|latest| model.is_latest(latest))
    }

    /// The id a Model is started with: its Latest's, the last one written.
    pub fn model_id(&self, model: &Model) -> Option<&ModelId> {
        self.latest(model).map(Latest::model_id)
    }

    /// The Latest of its model replaced: the others are retained, in their
    /// order, and the new one is pushed.
    pub fn with_latest(&mut self, latest: Latest) {
        let held = &mut self.configuration.latest_vector;
        held.retain(|kept| {
            !capsule::EVERY_MODEL
                .iter()
                .any(|model| model.is_latest(kept) && model.is_latest(&latest))
        });
        held.push(latest);
    }
}

/// Why the Matrix file could not be read or written, or holds no
/// configuration the Nexus can start from.
#[derive(Debug)]
pub enum MatrixFileError {
    /// The file could not be read or written.
    Unreachable {
        path: PathBuf,
        error: std::io::Error,
    },
    /// The file is not an archive of a `Matrix`.
    Unarchived { path: PathBuf, error: String },
    /// The configuration names no id for these Models.
    Incomplete { path: PathBuf, missing: Vec<Model> },
}

impl std::fmt::Display for MatrixFileError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Unreachable { path, error } => write!(formatter, "{}: {error}", path.display()),
            Self::Unarchived { path, error } => {
                write!(formatter, "{}: not a Matrix: {error}", path.display())
            }
            Self::Incomplete { path, missing } => {
                write!(formatter, "{}: no Latest for {missing:?}", path.display())
            }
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

    pub fn exists(&self) -> bool {
        self.path.exists()
    }

    /// The archive at the path, restored whatever its configuration.
    pub fn read(&self) -> Result<Matrix, MatrixFileError> {
        let bytes = std::fs::read(&self.path).map_err(|error| self.unreachable(error))?;
        Signal::<Matrix>::from(bytes)
            .restore()
            .map_err(|error| MatrixFileError::Unarchived {
                path: self.path.clone(),
                error: error.to_string(),
            })
    }

    /// The archive at the path, restored, with an id for every Model: what the
    /// Nexus starts from.
    pub fn read_complete(&self) -> Result<Matrix, MatrixFileError> {
        self.complete(self.read()?)
    }

    /// The Matrix, when its configuration names an id for every Model.
    pub fn complete(&self, matrix: Matrix) -> Result<Matrix, MatrixFileError> {
        let missing = matrix.missing();
        if missing.is_empty() {
            Ok(matrix)
        } else {
            Err(MatrixFileError::Incomplete {
                path: self.path.clone(),
                missing,
            })
        }
    }

    /// The Matrix archived whole beside the path, then renamed over it, so a
    /// reader sees the old file or the new and never half of one.
    pub fn write(&self, matrix: &Matrix) -> Result<(), MatrixFileError> {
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
        std::fs::rename(&next, &self.path).map_err(|error| self.unreachable(error))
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
    use capsule::signal::{ModelId, SextupleEffort};
    use codex_harness::matrix::Kept;
    use codex_harness::signal::{Observed, Presence, Server};
    use harness::{Offset, SessionId, State, Tokens, Transcripts, WorkId};
    use loom::{Aspect, Domain, Faculty, ThreadName};

    fn latest(model: &Model, id: &str) -> Latest {
        let id = ModelId(id.into());
        match model {
            Model::Fable(_) => Latest::Fable(id),
            Model::Opus(_) => Latest::Opus(id),
            Model::Sonnet(_) => Latest::Sonnet(id),
            Model::Haiku(_) => Latest::Haiku(id),
            Model::Astra(_) => Latest::Astra(id),
            Model::Sol(_) => Latest::Sol(id),
            Model::Luna(_) => Latest::Luna(id),
            Model::Terra(_) => Latest::Terra(id),
        }
    }

    fn matrix(latest_vector: Vec<Latest>) -> Matrix {
        Matrix::of(Configuration {
            server: Server("/example/run/codex.sock".into()),
            transcripts: Transcripts("/example/codex/sessions".into()),
            latest_vector,
        })
    }

    fn every() -> Vec<Latest> {
        capsule::EVERY_MODEL
            .iter()
            .map(|model| latest(model, &format!("{model:?}-id")))
            .collect()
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
        held.sessions.0.push(Kept {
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
            server: Server("/example/run/codex.sock".into()),
            directory: capsule::signal::Directory("/home/li/primary".into()),
            offset: Offset(1024),
            work_id_vector: vec![WorkId("b1".into())],
        });
        held.resets.0.push(SessionId("019b2f6e".into()));
        file.write(&held).expect("written");
        assert_eq!(file.read_complete().expect("read"), held);
        assert!(!directory
            .join(format!("{}.next", crate::MATRIX_FILE_NAME))
            .exists());
        let _ = std::fs::remove_dir_all(directory);
    }

    #[test]
    fn a_configuration_without_a_latest_for_every_model_is_not_one_to_start_from() {
        let directory = directory("incomplete");
        let file = MatrixFile::in_state(&directory);
        let opus = latest(
            &Model::Opus(capsule::signal::QuintupleEffort::Low),
            "claude-opus-5-5",
        );
        let held = matrix(vec![opus]);
        assert_eq!(
            held.missing(),
            capsule::EVERY_MODEL
                .iter()
                .filter(|model| !matches!(model, Model::Opus(_)))
                .cloned()
                .collect::<Vec<_>>()
        );
        file.write(&held).expect("written");
        assert!(matches!(
            file.read_complete(),
            Err(MatrixFileError::Incomplete { .. })
        ));
        // It is read all the same, as the tool that completes it reads it.
        assert_eq!(file.read().expect("read"), held);
        let _ = std::fs::remove_dir_all(directory);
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
    fn the_latest_of_a_model_is_replaced_whatever_the_effort_and_the_order_is_kept() {
        let mut held = matrix(every());
        let before = held.configuration.latest_vector.clone();
        let astra = Model::Astra(SextupleEffort::Ultra);
        let replacement = latest(&astra, "gpt-6.4-astra");
        held.with_latest(replacement.clone());
        assert_eq!(
            held.model_id(&astra),
            Some(&ModelId("gpt-6.4-astra".into()))
        );
        assert_eq!(held.configuration.latest_vector.len(), 8);
        assert_eq!(held.configuration.latest_vector.last(), Some(&replacement));
        let others: Vec<_> = held
            .configuration
            .latest_vector
            .iter()
            .filter(|kept| !matches!(kept, Latest::Astra(_)))
            .collect();
        let before_others: Vec<_> = before
            .iter()
            .filter(|kept| !matches!(kept, Latest::Astra(_)))
            .collect();
        assert_eq!(others, before_others);
    }
}
