//! The Nexus's Memory on memory-engine: one family of sessions, one of the
//! malformed rows read past, the configuration, and the hooks with how they
//! were last installed, each batch committed whole or not at all.

use std::path::Path;

use memory_engine::{
    Decision, Engine, EngineOpen, EngineRecord, FamilyName, MemoryDefinition, MemoryUpgrades,
    MemoryVersion, QueryPlan, RecordKey, SchemaHash, SchemaVersion, TableDescriptor, TableName,
    TableReference, UpgradeFrom, UpgradeOutcome,
};
use meta_signal_codex_harness_nexus::{
    CodexExecutable, CodexHomes, Configuration, HookClient, HookConfiguration, HookName, Hooks,
    Installations,
};
use signal::Following;
use signal_codex_harness_nexus::{Changed, Diagnostic};

use crate::diagnosing::Diagnosing as _;
use crate::generated::folding::SessionChange;
use crate::generated::memory::{
    InstalledHomes, MalformedRecord, SessionRecord, StoredConfiguration, StoredHooks,
};
use crate::generated::runtime::{Keepable, Planned, Remembering, Sessional, Settable};

const SCHEMA_VERSION: SchemaVersion = SchemaVersion::new(1);
const SESSIONS: TableName = TableName::new("codex_harness_sessions_v1");
const MALFORMED: TableName = TableName::new("codex_harness_malformed_rows_v1");
const CONFIGURATION: TableName = TableName::new("codex_harness_configuration_v1");
const CONFIGURATION_KEY: &str = "configuration";
const HOOKS: TableName = TableName::new("codex_harness_hooks_v1");
const HOOKS_KEY: &str = "hooks";

impl EngineRecord for SessionRecord {
    fn record_key(&self) -> RecordKey {
        RecordKey::new(self.session_id.0.clone())
    }
}

/// A malformed row is one place in one rollout: its flow and its offset.
impl EngineRecord for MalformedRecord {
    fn record_key(&self) -> RecordKey {
        RecordKey::new(format!("{}@{}", self.flow_id.0, self.byte_offset.0))
    }
}

impl EngineRecord for StoredConfiguration {
    fn record_key(&self) -> RecordKey {
        RecordKey::new(CONFIGURATION_KEY)
    }
}

impl EngineRecord for StoredHooks {
    fn record_key(&self) -> RecordKey {
        RecordKey::new(HOOKS_KEY)
    }
}

/// The hooks as they are to be kept, whole.
impl Keepable for StoredHooks {
    fn kept(&self) -> StoredHooks {
        self.clone()
    }
}

/// A family names itself once, so it is declared and registered alike.
pub trait Familial: Sized {
    fn descriptor() -> TableDescriptor<Self>;
}

impl Familial for SessionRecord {
    fn descriptor() -> TableDescriptor<Self> {
        TableDescriptor::new(
            SESSIONS,
            FamilyName::new("codex-harness-session"),
            SchemaHash::for_label("codex-harness-session-v1"),
        )
    }
}

impl Familial for MalformedRecord {
    fn descriptor() -> TableDescriptor<Self> {
        TableDescriptor::new(
            MALFORMED,
            FamilyName::new("codex-harness-malformed-row"),
            SchemaHash::for_label("codex-harness-malformed-row-v1"),
        )
    }
}

impl Familial for StoredConfiguration {
    fn descriptor() -> TableDescriptor<Self> {
        TableDescriptor::new(
            CONFIGURATION,
            FamilyName::new("codex-harness-configuration"),
            SchemaHash::for_label("codex-harness-configuration-v2"),
        )
    }
}

impl Familial for StoredHooks {
    fn descriptor() -> TableDescriptor<Self> {
        TableDescriptor::new(
            HOOKS,
            FamilyName::new("codex-harness-hooks"),
            Self::schema_hash(),
        )
        .with_predecessor::<StoredTextHooks>()
    }
}

impl MemoryDefinition for StoredHooks {
    fn memory_version() -> MemoryVersion {
        MemoryVersion::new(2)
    }

    fn schema_hash() -> SchemaHash {
        SchemaHash::for_label("codex-harness-hooks-v2")
    }
}

/// The hook row as kept by 0.7.0, before HookName became a closed list.
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug)]
struct StoredTextHooks {
    hook_configuration: TextHookConfiguration,
    installed_homes: InstalledHomes,
    installations: Installations,
}

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug)]
struct TextHookConfiguration {
    hooks: TextHooks,
    hook_client_option: Option<HookClient>,
    codex_homes_option: Option<CodexHomes>,
    codex_executable_option: Option<CodexExecutable>,
}

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug)]
struct TextHooks(Vec<TextHookName>);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug)]
struct TextHookName(String);

impl EngineRecord for StoredTextHooks {
    fn record_key(&self) -> RecordKey {
        RecordKey::new(HOOKS_KEY)
    }
}

impl MemoryDefinition for StoredTextHooks {
    fn memory_version() -> MemoryVersion {
        MemoryVersion::new(1)
    }

    fn schema_hash() -> SchemaHash {
        SchemaHash::for_label("codex-harness-hooks-v1")
    }
}

impl UpgradeFrom<StoredTextHooks> for StoredHooks {
    type Refusal = String;

    fn upgrade_from(before: StoredTextHooks) -> Decision<Self, Self::Refusal> {
        let configuration = before.hook_configuration;
        let mut names = Vec::with_capacity(configuration.hooks.0.len());
        for name in configuration.hooks.0 {
            names.push(match name.0.as_str() {
                "SessionStart" => HookName::SessionStart,
                "PermissionRequest" => HookName::PermissionRequest,
                "PostToolUse" => HookName::PostToolUse,
                "PostCompact" => HookName::PostCompact,
                _ => return Decision::Refused(name.0),
            });
        }
        Decision::Ready(Self {
            hook_configuration: HookConfiguration {
                hooks: Hooks(names),
                hook_client_option: configuration.hook_client_option,
                codex_homes_option: configuration.codex_homes_option,
                codex_executable_option: configuration.codex_executable_option,
            },
            installed_homes: before.installed_homes,
            installations: before.installations,
        })
    }
}

/// The engine and a reference to each family it holds.
pub struct Store {
    engine: Engine,
    sessions: TableReference<SessionRecord>,
    malformed: TableReference<MalformedRecord>,
    configuration: TableReference<StoredConfiguration>,
    hooks: TableReference<StoredHooks>,
}

/// A store is opened at its path, every family declared in the open.
pub trait Opening: Sized {
    fn open(path: &Path) -> Result<Self, Diagnostic>;
}

impl Opening for Store {
    fn open(path: &Path) -> Result<Self, Diagnostic> {
        if let Some(directory) = path.parent() {
            std::fs::create_dir_all(directory).map_err(|error| error.diagnostic())?;
        }
        let mut engine = Engine::open(
            EngineOpen::new(path, SCHEMA_VERSION)
                .with_family(&SessionRecord::descriptor())
                .with_family(&MalformedRecord::descriptor())
                .with_family(&StoredConfiguration::descriptor())
                .with_family(&StoredHooks::descriptor()),
        )
        .map_err(|error| error.diagnostic())?;
        let sessions = engine
            .register_table(SessionRecord::descriptor())
            .map_err(|error| error.diagnostic())?;
        let malformed = engine
            .register_table(MalformedRecord::descriptor())
            .map_err(|error| error.diagnostic())?;
        let configuration = engine
            .register_table(StoredConfiguration::descriptor())
            .map_err(|error| error.diagnostic())?;
        let hooks = match engine.upgrade_table::<StoredTextHooks, _>(StoredHooks::descriptor()) {
            UpgradeOutcome::AlreadyCurrent(table) => table,
            UpgradeOutcome::Upgraded(receipt) => receipt.table(),
            failure => {
                return Err(Diagnostic(format!(
                    "the hook row could not be upgraded: {failure:?}"
                )));
            }
        };
        Ok(Self {
            engine,
            sessions,
            malformed,
            configuration,
            hooks,
        })
    }
}

impl Remembering for Store {
    fn recall<N: Sessional>(&self, input: N) -> Result<Option<SessionRecord>, Diagnostic> {
        let snapshot = self
            .engine
            .match_records(QueryPlan::key(
                self.sessions,
                RecordKey::new(input.session().0),
            ))
            .map_err(|error| error.diagnostic())?;
        match snapshot.records() {
            [] => Ok(None),
            [record] => Ok(Some(record.clone())),
            records => Err(Diagnostic(format!(
                "{} session records under one key",
                records.len()
            ))),
        }
    }

    fn recall_all(&self) -> Result<Vec<SessionRecord>, Diagnostic> {
        Ok(self
            .engine
            .match_records(QueryPlan::all(self.sessions))
            .map_err(|error| error.diagnostic())?
            .records()
            .to_vec())
    }

    fn commit<N: Planned>(&self, input: N) -> Result<Vec<Changed>, Diagnostic> {
        let plan = input.plan();
        let commit = self.engine.begin_atomic_commit();
        let mut commit = match plan.session_change {
            SessionChange::Registered(record) => commit.assert(self.sessions, record),
            SessionChange::Updated(record) => commit.mutate(self.sessions, record),
        };
        for record in plan.malformed_record_vector {
            commit = commit.assert(self.malformed, record);
        }
        self.engine
            .commit_atomic(commit)
            .map_err(|error| error.diagnostic())?;
        Ok(plan.changed_vector)
    }

    fn configuration(&self) -> Result<Configuration, Diagnostic> {
        let snapshot = self
            .engine
            .match_records(QueryPlan::all(self.configuration))
            .map_err(|error| error.diagnostic())?;
        match snapshot.records() {
            [] => Ok(Configuration {
                text_budget_option: None,
                flows_root_option: None,
                identity_producer_option: None,
                sessions_directories_option: None,
                thread_databases_option: None,
                subscriber_capacity_option: None,
            }),
            [stored] => Ok(stored.configuration.clone()),
            records => Err(Diagnostic(format!(
                "{} configuration records",
                records.len()
            ))),
        }
    }

    fn configure<N: Settable>(&self, input: N) -> Result<Configuration, Diagnostic> {
        let present = !self
            .engine
            .match_records(QueryPlan::all(self.configuration))
            .map_err(|error| error.diagnostic())?
            .records()
            .is_empty();
        let configuration = Configuration::after(self.configuration()?, input.setting());
        let stored = StoredConfiguration {
            configuration: configuration.clone(),
        };
        let commit = self.engine.begin_atomic_commit();
        let commit = if present {
            commit.mutate(self.configuration, stored)
        } else {
            commit.assert(self.configuration, stored)
        };
        self.engine
            .commit_atomic(commit)
            .map_err(|error| error.diagnostic())?;
        Ok(configuration)
    }

    /// The hooks as kept; a store that has kept none holds no hook, nothing
    /// set to install them with, and no installation.
    fn hooks(&self) -> Result<StoredHooks, Diagnostic> {
        let snapshot = self
            .engine
            .match_records(QueryPlan::all(self.hooks))
            .map_err(|error| error.diagnostic())?;
        match snapshot.records() {
            [] => Ok(StoredHooks {
                hook_configuration: HookConfiguration {
                    hooks: Hooks(vec![]),
                    hook_client_option: None,
                    codex_homes_option: None,
                    codex_executable_option: None,
                },
                installed_homes: InstalledHomes(vec![]),
                installations: Installations(vec![]),
            }),
            [stored] => Ok(stored.clone()),
            records => Err(Diagnostic(format!("{} hook records", records.len()))),
        }
    }

    fn keep_hooks<N: Keepable>(&self, input: N) -> Result<StoredHooks, Diagnostic> {
        let present = !self
            .engine
            .match_records(QueryPlan::all(self.hooks))
            .map_err(|error| error.diagnostic())?
            .records()
            .is_empty();
        let stored = input.kept();
        let commit = self.engine.begin_atomic_commit();
        let commit = if present {
            commit.mutate(self.hooks, stored.clone())
        } else {
            commit.assert(self.hooks, stored.clone())
        };
        self.engine
            .commit_atomic(commit)
            .map_err(|error| error.diagnostic())?;
        Ok(stored)
    }
}
