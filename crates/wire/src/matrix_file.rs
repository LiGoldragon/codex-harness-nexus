//! The Matrix and the file it is kept in. A session outlives a restart of the
//! Nexus, so the whole Matrix is one archive in the place's state directory:
//! the translator's tool writes its configuration, and the Nexus reads it
//! when it starts and rewrites it whole before each answer that changed it.
//! How far each session's rollout was read is written with the next change
//! of anything else.

use capsule::signal::{Latest, Model, ModelId};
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
    /// written, so it holds one for a model's variant at most, the last.
    pub fn of(configuration: Configuration) -> Self {
        let latests = configuration.latest_vector;
        let mut matrix = Self {
            configuration: Configuration {
                latest_vector: Vec::new(),
                ..configuration
            },
            sessions: Sessions(Vec::new()),
            resets: Resets(Vec::new()),
        };
        for latest in latests {
            matrix.with_latest(latest);
        }
        matrix
    }

    /// This Matrix with the configuration given, its sessions and its resets
    /// kept.
    pub fn with_configuration(self, configuration: Configuration) -> Self {
        Self {
            sessions: self.sessions,
            resets: self.resets,
            ..Self::of(configuration)
        }
    }

    /// The id a Model is started with: the Latest of its variant, its effort
    /// not read, or none when no Latest is held for it.
    pub fn model_id(&self, model: &Model) -> Option<&ModelId> {
        self.configuration
            .latest_vector
            .iter()
            .find(|held| Self::same_variant(&held.model, model))
            .map(|held| &held.model_id)
    }

    /// The Latest of its model's variant replaced, whatever the effort either
    /// is written at: the others are retained, in their order, and the new
    /// one is pushed.
    pub fn with_latest(&mut self, latest: Latest) {
        self.configuration
            .latest_vector
            .retain(|held| !Self::same_variant(&held.model, &latest.model));
        self.configuration.latest_vector.push(latest);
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
                        server,
                        directory,
                        offset: _,
                        work_id_vector,
                    } = now;
                    observed != &then.observed
                        || server != &then.server
                        || directory != &then.directory
                        || work_id_vector != &then.work_id_vector
                })
    }

    /// Two models of one variant, whatever their efforts: the one place that
    /// says how a Latest is looked up.
    fn same_variant(left: &Model, right: &Model) -> bool {
        std::mem::discriminant(left) == std::mem::discriminant(right)
    }
}

/// The Matrix as the 1.0.0 file kept it: a Latest was one of eight variants,
/// each holding an id, paired with the eight of Model. Read only, to upgrade
/// a file written by that version.
mod legacy {
    use super::Matrix as Current;
    use capsule::signal::{Model, ModelId, QuintupleEffort, SextupleEffort};
    use codex_harness::matrix::{Configuration as CurrentConfiguration, Resets, Sessions};
    use codex_harness::signal::Server;

    #[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq)]
    pub enum Latest {
        Fable(ModelId),
        Opus(ModelId),
        Sonnet(ModelId),
        Haiku(ModelId),
        Astra(ModelId),
        Sol(ModelId),
        Luna(ModelId),
        Terra(ModelId),
    }

    #[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq)]
    pub struct Configuration {
        pub server: Server,
        pub transcripts: harness::Transcripts,
        pub latest_vector: Vec<Latest>,
    }

    #[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq)]
    pub struct Matrix {
        pub configuration: Configuration,
        pub sessions: Sessions,
        pub resets: Resets,
    }

    impl Latest {
        /// The Latest of the same variant, now of a model at its lowest
        /// effort: the old Latest said nothing of an effort.
        fn upgraded(self) -> capsule::signal::Latest {
            let (model, model_id) = match self {
                Self::Fable(id) => (Model::Fable(QuintupleEffort::Low), id),
                Self::Opus(id) => (Model::Opus(QuintupleEffort::Low), id),
                Self::Sonnet(id) => (Model::Sonnet(QuintupleEffort::Low), id),
                Self::Haiku(id) => (Model::Haiku(QuintupleEffort::Low), id),
                Self::Astra(id) => (Model::Astra(SextupleEffort::Low), id),
                Self::Sol(id) => (Model::Sol(SextupleEffort::Low), id),
                Self::Luna(id) => (Model::Luna(QuintupleEffort::Low), id),
                Self::Terra(id) => (Model::Terra(SextupleEffort::Low), id),
            };
            capsule::signal::Latest { model, model_id }
        }
    }

    impl Matrix {
        /// The Matrix of the current format: each Latest upgraded, in the
        /// order written, the last of a variant standing, as the old lookup
        /// read it.
        pub fn upgraded(self) -> Current {
            let configuration = CurrentConfiguration {
                server: self.configuration.server,
                transcripts: self.configuration.transcripts,
                latest_vector: self
                    .configuration
                    .latest_vector
                    .into_iter()
                    .map(Latest::upgraded)
                    .collect(),
            };
            Current {
                sessions: self.sessions,
                resets: self.resets,
                ..Current::of(configuration)
            }
        }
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
    /// The file is not an archive of a `Matrix`.
    Unarchived { path: PathBuf, error: String },
}

impl std::fmt::Display for MatrixFileError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Unreachable { path, error } => write!(formatter, "{}: {error}", path.display()),
            Self::Unarchived { path, error } => {
                write!(formatter, "{}: not a Matrix: {error}", path.display())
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

    /// The archive at the path, restored. A file the 1.0.0 Nexus wrote is
    /// upgraded in memory: [`Self::open`] is what keeps it so.
    pub fn read(&self) -> Result<Matrix, MatrixFileError> {
        self.read_kept().map(|(matrix, _)| matrix)
    }

    /// The Matrix a Nexus starts from: the archive at the path, upgraded if it
    /// is of the 1.0.0 format, and then written again whole in the current
    /// one, so the file is upgraded on open, once.
    pub fn open(&self) -> Result<Matrix, MatrixFileError> {
        let (matrix, upgraded) = self.read_kept()?;
        if upgraded {
            self.write(&matrix)?;
        }
        Ok(matrix)
    }

    /// The Matrix, and whether the file held the 1.0.0 format. The current
    /// one is tried first; an archive that is not of it is tried as the
    /// 1.0.0's. An old archive holding Latests does not restore as the
    /// current one (tested, ids inline and not); the file carries no marker.
    fn read_kept(&self) -> Result<(Matrix, bool), MatrixFileError> {
        let bytes = std::fs::read(&self.path).map_err(|error| self.unreachable(error))?;
        let current = Signal::<Matrix>::from(bytes.clone()).restore();
        match current {
            Ok(matrix) => Ok((matrix, false)),
            Err(error) => Signal::<legacy::Matrix>::from(bytes)
                .restore()
                .map(|matrix| (matrix.upgraded(), true))
                .map_err(|_| MatrixFileError::Unarchived {
                    path: self.path.clone(),
                    error: error.to_string(),
                }),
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
    use capsule::signal::{QuintupleEffort, SextupleEffort};
    use codex_harness::signal::{Observed, Presence, Server};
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

    fn matrix(latest_vector: Vec<Latest>) -> Matrix {
        Matrix::of(Configuration {
            server: Server("/example/run/codex.sock".into()),
            transcripts: Transcripts("/example/codex/sessions".into()),
            latest_vector,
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
            server: Server("/example/run/codex.sock".into()),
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
        assert_eq!(file.open().expect("read"), held);
        assert_eq!(file.read().expect("read"), held);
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
        let mut waiting = held.clone();
        waiting.resets.0.push(SessionId("other".into()));
        assert!(waiting.changed_beyond_offsets(&written));
        let mut configured = held.clone();
        configured.configuration.server = Server("/example/run/other.sock".into());
        assert!(configured.changed_beyond_offsets(&written));
        assert!(matrix(every()).changed_beyond_offsets(&written));
    }

    #[test]
    fn a_configuration_without_a_latest_for_a_model_is_one_to_start_from() {
        let directory = directory("partial");
        let file = MatrixFile::in_state(&directory);
        let held = matrix(vec![latest(
            Model::Opus(QuintupleEffort::Low),
            "claude-opus-5-5",
        )]);
        file.write(&held).expect("written");
        let opened = file.open().expect("read");
        assert_eq!(opened, held);
        assert!(opened
            .model_id(&Model::Opus(QuintupleEffort::Max))
            .is_some());
        assert_eq!(opened.model_id(&Model::Astra(SextupleEffort::Low)), None);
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
    fn the_latest_of_a_variant_is_replaced_whatever_the_effort_and_the_order_is_kept() {
        let mut held = matrix(every());
        let before = held.configuration.latest_vector.clone();
        // Held at Medium; written at Ultra.
        let replacement = latest(Model::Astra(SextupleEffort::Ultra), "gpt-6.4-astra");
        held.with_latest(replacement.clone());
        // Its id is the one of the variant, whatever effort a model carries.
        for effort in [
            SextupleEffort::Low,
            SextupleEffort::Medium,
            SextupleEffort::Ultra,
        ] {
            assert_eq!(
                held.model_id(&Model::Astra(effort)),
                Some(&ModelId("gpt-6.4-astra".into()))
            );
        }
        assert_eq!(held.configuration.latest_vector.len(), 8);
        assert_eq!(held.configuration.latest_vector.last(), Some(&replacement));
        let others = |latests: &[Latest]| -> Vec<Latest> {
            latests
                .iter()
                .filter(|kept| !matches!(kept.model, Model::Astra(_)))
                .cloned()
                .collect()
        };
        assert_eq!(others(&held.configuration.latest_vector), others(&before));
    }

    #[test]
    fn a_variant_written_twice_in_a_configuration_keeps_the_last() {
        let held = matrix(vec![
            latest(Model::Sol(SextupleEffort::Low), "gpt-6.2-sol"),
            latest(Model::Luna(QuintupleEffort::Low), "gpt-6-luna"),
            latest(Model::Sol(SextupleEffort::High), "gpt-6.3-sol"),
        ]);
        assert_eq!(held.configuration.latest_vector.len(), 2);
        assert_eq!(
            held.model_id(&Model::Sol(SextupleEffort::Medium)),
            Some(&ModelId("gpt-6.3-sol".into()))
        );
    }

    fn old_latests() -> Vec<legacy::Latest> {
        let id = |text: &str| ModelId(text.into());
        vec![
            legacy::Latest::Fable(id("claude-fable-5-2")),
            legacy::Latest::Opus(id("claude-opus-5-5")),
            legacy::Latest::Sonnet(id("sonnet")),
            legacy::Latest::Haiku(id("claude-haiku-5-5")),
            legacy::Latest::Astra(id("gpt-6.3-astra")),
            legacy::Latest::Sol(id("gpt-6.2-sol")),
            legacy::Latest::Luna(id("gpt-6-l")),
            legacy::Latest::Terra(id("gpt-6.1-terra")),
        ]
    }

    fn old_matrix(latest_vector: Vec<legacy::Latest>) -> legacy::Matrix {
        legacy::Matrix {
            configuration: legacy::Configuration {
                server: Server("/example/run/codex.sock".into()),
                transcripts: Transcripts("/example/codex/sessions".into()),
                latest_vector,
            },
            sessions: Sessions(vec![kept()]),
            resets: Resets(vec![SessionId("019b2f6e".into())]),
        }
    }

    fn write_old(file: &MatrixFile, old: &legacy::Matrix) {
        let archive = old.signalize().expect("archived");
        std::fs::write(&file.path, archive.bytes()).expect("written");
    }

    #[test]
    fn a_file_of_the_old_format_is_upgraded_on_open_each_latest_at_its_lowest_effort() {
        let directory = directory("upgrade");
        let file = MatrixFile::in_state(&directory);
        write_old(&file, &old_matrix(old_latests()));
        let opened = file.open().expect("upgraded");
        let id = |text: &str| ModelId(text.into());
        assert_eq!(
            opened.configuration.latest_vector,
            vec![
                latest(Model::Fable(QuintupleEffort::Low), "claude-fable-5-2"),
                latest(Model::Opus(QuintupleEffort::Low), "claude-opus-5-5"),
                latest(Model::Sonnet(QuintupleEffort::Low), "sonnet"),
                latest(Model::Haiku(QuintupleEffort::Low), "claude-haiku-5-5"),
                latest(Model::Astra(SextupleEffort::Low), "gpt-6.3-astra"),
                latest(Model::Sol(SextupleEffort::Low), "gpt-6.2-sol"),
                latest(Model::Luna(QuintupleEffort::Low), "gpt-6-l"),
                latest(Model::Terra(SextupleEffort::Low), "gpt-6.1-terra"),
            ]
        );
        // The effort of a model is not read in the lookup.
        assert_eq!(
            opened.model_id(&Model::Astra(SextupleEffort::Ultra)),
            Some(&id("gpt-6.3-astra"))
        );
        // Its sessions and its resets are kept.
        assert_eq!(opened.sessions, Sessions(vec![kept()]));
        assert_eq!(opened.resets, Resets(vec![SessionId("019b2f6e".into())]));
        // The file is the current format from then on, and a second open
        // finds it so and leaves it as it is.
        let upgraded_bytes = std::fs::read(&file.path).expect("read");
        assert!(Signal::<Matrix>::from(upgraded_bytes.clone())
            .restore()
            .is_ok());
        assert_eq!(file.open().expect("read again"), opened);
        assert_eq!(std::fs::read(&file.path).expect("read"), upgraded_bytes);
        let _ = std::fs::remove_dir_all(directory);
    }

    #[test]
    fn a_file_of_the_old_format_that_holds_no_latest_is_upgraded_all_the_same() {
        let directory = directory("upgrade-empty");
        let file = MatrixFile::in_state(&directory);
        write_old(&file, &old_matrix(Vec::new()));
        let opened = file.open().expect("upgraded");
        assert!(opened.configuration.latest_vector.is_empty());
        assert_eq!(opened.sessions, Sessions(vec![kept()]));
        assert_eq!(opened.resets, Resets(vec![SessionId("019b2f6e".into())]));
        let _ = std::fs::remove_dir_all(directory);
    }

    #[test]
    fn an_old_file_is_never_taken_for_the_current_format() {
        // Ids short enough to be kept inline in the archive, and long ones,
        // and every one that can be written: none restores as the current
        // Matrix, so none is read with another's meaning.
        for id in [
            "a",
            "gpt",
            "gpt-6.3",
            "gpt-6.3-astra",
            "claude-fable-5-2-and-more",
        ] {
            let latests = old_latests()
                .into_iter()
                .map(|_| legacy::Latest::Astra(ModelId(id.into())))
                .collect();
            let archive = old_matrix(latests).signalize().expect("archived");
            assert!(
                Signal::<Matrix>::from(archive.bytes().to_vec())
                    .restore()
                    .is_err(),
                "{id}"
            );
        }
    }
}
