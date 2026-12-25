//! The running Nexus: its Memory, its translator, and the publishers its
//! subscribers follow. Each operation is attempted through the translator's
//! emissions, folded into the session it names, committed whole, and only
//! then published.

use std::sync::{Mutex, MutexGuard};

use harness::{FilePath, Observable};
use meta_signal_codex_harness_nexus::{
    Configuration, ConfigurationChange, ConfigurationReadout, ConfigurationRefusal,
    HookConfiguration, Set,
};
use nexus::{Capacity, CapacityRefusal, Publisher, Publishing};
use signal::Following as _;
use signal_codex_harness_nexus::{
    Changed, Diagnostic, FoldRefusal, Hook, MemoryFault, Observation, Observations, Output,
    ReportFailure, RolloutFailure,
};
use translator_serving::{DepthLimit, NodeLimit, TextLimits, ValidTextBudget};

use crate::carried::Carried;
use crate::generated::emission::{
    ClaimIdentity_Data, FindRollout_Data, FlowsRoot, HomeInstalls, IdentityClaim_Data,
    IdentityProducer, Install_Data, RolloutFinding_Data, RolloutIdentity_Data, RolloutReading_Data,
};
use crate::generated::folding::Folding;
use crate::generated::memory::{Rollout, SessionRecord, StoredHooks, Watch};
use crate::generated::operation::{EventBatch, Operation, Outcome, ReportedUnobserved_Data};
use crate::generated::runtime::{
    Attempting, NamingPaths, Observing, Operable, Performed, Performing, ReadyConfiguration,
    Readying, Remembering, Sessional,
};
use crate::installing::{Installing as _, Outcomes as _, Reaching as _};
use crate::store::Store;
use crate::watching::{Replacing as _, SessionsWatch};

/// The Nexus whole. Its translator carries every emission; its publishers
/// exist once the subscriber capacity is configured; its watch of the
/// sessions directories is opened as they are set.
///
/// Its locks are taken in one order: the serial lock, then the watch, then
/// a publisher.
pub struct HarnessNexus<Translator> {
    pub store: Store,
    pub translator: Translator,
    pub serial: Mutex<()>,
    pub observations: Mutex<Option<Publisher<Observations, Changed>>>,
    pub configurations: Mutex<Option<Publisher<ConfigurationReadout, ConfigurationChange>>>,
    pub sessions_watch: Mutex<SessionsWatch>,
}

impl Readying for Configuration {
    fn ready(&self) -> Option<ReadyConfiguration> {
        Some(ReadyConfiguration {
            flows_root: self.flows_root_option.clone()?,
            identity_producer: self.identity_producer_option.clone()?,
            sessions_directories: self.sessions_directories_option.clone()?,
            thread_databases: self.thread_databases_option.clone()?,
            subscriber_capacity: self.subscriber_capacity_option?,
        })
    }
}

/// The configuration as it is read out: what is recorded, the hooks and how
/// they were last installed, and the sessions directories recorded but not
/// yet there, which the Nexus awaits.
pub trait ConfigurationReading {
    fn readout(&self) -> Result<ConfigurationReadout, Diagnostic>;
}

impl<Translator> ConfigurationReading for HarnessNexus<Translator> {
    fn readout(&self) -> Result<ConfigurationReadout, Diagnostic> {
        let configuration = self.store.configuration()?;
        let hooks = self.store.hooks()?;
        Ok(ConfigurationReadout {
            configuration,
            hook_configuration: hooks.hook_configuration,
            awaited_directories: self.sessions_watch.locked().awaited(),
            installations: hooks.installations,
        })
    }
}

/// A hook setting is kept with the hooks, never in the configuration. Once
/// the hooks name their client, their homes and the Codex that records their
/// trust, each such setting installs them, and how each home was installed is
/// kept and published; a home whose trust could not be recorded keeps its
/// merge and says so. Called with the serial lock held.
trait HookConfiguring {
    fn configure_hooks(&self, set: &Set) -> Result<Set, ConfigurationRefusal>;
}

impl<Translator> HookConfiguring for HarnessNexus<Translator>
where
    Install_Data: Carried<Translator, Outcome = HomeInstalls>,
{
    fn configure_hooks(&self, set: &Set) -> Result<Set, ConfigurationRefusal> {
        let unrecorded = |diagnostic: Diagnostic| {
            ConfigurationRefusal::Unrecorded(meta_signal_codex_harness_nexus::Diagnostic(
                diagnostic.0,
            ))
        };
        let stored = self.store.hooks().map_err(unrecorded)?;
        let hook_configuration = HookConfiguration::after(stored.hook_configuration, set.clone());
        let install = hook_configuration.install(stored.installed_homes.clone());
        let (installed_homes, installations) = match &install {
            Some(install) => {
                let outcomes = install
                    .carried(&self.translator)
                    .unwrap_or_else(|unobserved| install.unmerged(&unobserved));
                (outcomes.installed_homes(), outcomes.installations())
            }
            None => (stored.installed_homes, stored.installations),
        };
        self.store
            .keep_hooks(StoredHooks {
                hook_configuration,
                installed_homes,
                installations: installations.clone(),
            })
            .map_err(unrecorded)?;
        if let Some(publisher) = self.configurations.locked().as_ref() {
            publisher.publish(ConfigurationChange::Set(set.clone()));
            if install.is_some() {
                publisher.publish(ConfigurationChange::Installations(installations));
            }
        }
        Ok(set.clone())
    }
}

/// A mutex held through a panic elsewhere: its value is still the
/// Nexus's, so the guard is taken back from the poisoning.
pub trait Locking<Value> {
    fn locked(&self) -> MutexGuard<'_, Value>;
}

impl<Value> Locking<Value> for Mutex<Value> {
    fn locked(&self) -> MutexGuard<'_, Value> {
        self.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

impl<Translator> Attempting for HarnessNexus<Translator>
where
    FindRollout_Data: Carried<Translator, Outcome = RolloutFinding_Data>,
    ClaimIdentity_Data: Carried<Translator, Outcome = IdentityClaim_Data>,
    Watch: Carried<Translator, Outcome = RolloutReading_Data>,
    FilePath: Carried<Translator, Outcome = RolloutIdentity_Data>,
{
    fn attempt<N: Operable>(&self, input: N) -> Result<Outcome, ReportFailure> {
        let ready = self
            .store
            .configuration()
            .map_err(Diagnostic::report_failure)?
            .ready()
            .ok_or(ReportFailure::Unconfigured)?;
        match input.operation() {
            Operation::Reporting(hook) => {
                let session = hook.session();
                let record = self
                    .store
                    .recall(session.clone())
                    .map_err(Diagnostic::report_failure)?;
                let flow_id = match (&record, &hook) {
                    (Some(record), _) => record.observed.flow_id.clone(),
                    (None, Hook::SessionStart(_)) => match (ClaimIdentity_Data {
                        session_id: session.clone(),
                        flows_root: FlowsRoot(ready.flows_root.0.clone()),
                        identity_producer: IdentityProducer(ready.identity_producer.0.clone()),
                    })
                    .carried(&self.translator)
                    // A new session's record needs its identity, so an
                    // emission that goes unobserved here records nothing.
                    .map_err(ReportFailure::Unobserved)?
                    {
                        IdentityClaim_Data::FlowId(flow_id) => flow_id,
                        IdentityClaim_Data::IdentityFailure(failure) => {
                            return Err(ReportFailure::IdentityFailure(failure));
                        }
                    },
                    (None, _) => return Err(ReportFailure::Unregistered(session)),
                };
                let (rollout_option, unobserved_option) = match (&hook, &record) {
                    // A rollout already watched stays as it is watched.
                    (
                        _,
                        Some(SessionRecord {
                            rollout: Rollout::Watch(_),
                            ..
                        }),
                    ) => (None, None),
                    (Hook::SessionStart(start), _) => match &start.file_path_option {
                        Some(path) => (Some(Rollout::Pending(path.clone())), None),
                        None => match (FindRollout_Data {
                            session_id: session.clone(),
                            thread_databases: ready.thread_databases.clone(),
                        })
                        .carried(&self.translator)
                        {
                            Ok(RolloutFinding_Data::FilePath(path)) => {
                                (Some(Rollout::Pending(path)), None)
                            }
                            Ok(RolloutFinding_Data::Unfound) => (Some(Rollout::Unlocated), None),
                            // The session is recorded whatever happens to
                            // the emission: its rollout stays as the Memory
                            // holds it, unlocated for a new session, and the
                            // watch finds it by its first row at its next
                            // write.
                            Err(unobserved) => (None, Some(unobserved)),
                        },
                    },
                    _ => (None, None),
                };
                let event_batch = EventBatch {
                    session_id: session,
                    flow_id,
                    observation_vector: hook.events().into_iter().map(Observation::Event).collect(),
                    rollout_option,
                };
                Ok(match unobserved_option {
                    None => Outcome::Reported(event_batch),
                    Some(unobserved) => Outcome::ReportedUnobserved(ReportedUnobserved_Data {
                        event_batch,
                        unobserved,
                    }),
                })
            }
            Operation::Reading(watch) => {
                let record = self
                    .store
                    .recall_all()
                    .map_err(Diagnostic::report_failure)?
                    .into_iter()
                    .find(|record| record.observed.flow_id == watch.flow_id)
                    .ok_or_else(|| ReportFailure::UnknownFlow(watch.flow_id.clone()))?;
                match watch
                    .carried(&self.translator)
                    .map_err(ReportFailure::Unobserved)?
                {
                    RolloutReading_Data::Read(read) => Ok(Outcome::Read(EventBatch {
                        session_id: record.session_id,
                        flow_id: watch.flow_id.clone(),
                        observation_vector: read.observation_vector,
                        rollout_option: Some(Rollout::Watch(Watch {
                            flow_id: watch.flow_id,
                            file_path: watch.file_path,
                            byte_offset: read.byte_offset,
                        })),
                    })),
                    RolloutReading_Data::Unreadable(diagnostic) => Err(
                        ReportFailure::RolloutFailure(RolloutFailure::Unread(diagnostic)),
                    ),
                }
            }
            Operation::Discovering(path) => {
                let records = self
                    .store
                    .recall_all()
                    .map_err(Diagnostic::report_failure)?;
                let attached = |record: SessionRecord| {
                    Outcome::Discovered(Some(EventBatch {
                        session_id: record.session_id,
                        flow_id: record.observed.flow_id.clone(),
                        observation_vector: vec![],
                        rollout_option: Some(Rollout::Watch(Watch {
                            flow_id: record.observed.flow_id,
                            file_path: path.clone(),
                            byte_offset: signal_codex_harness_nexus::ByteOffset(0),
                        })),
                    }))
                };
                // The path a hook named attaches as it is, read for nothing.
                if let Some(record) = records
                    .iter()
                    .find(|record| record.rollout == Rollout::Pending(path.clone()))
                {
                    return Ok(attached(record.clone()));
                }
                // A path no hook named is identified by its first row, and
                // attaches only to a known session still unlocated.
                match path
                    .carried(&self.translator)
                    .map_err(ReportFailure::Unobserved)?
                {
                    RolloutIdentity_Data::SessionId(session) => Ok(records
                        .into_iter()
                        .find(|record| {
                            record.session_id == session && record.rollout == Rollout::Unlocated
                        })
                        .map_or(Outcome::Discovered(None), attached)),
                    RolloutIdentity_Data::Unidentified => Ok(Outcome::Discovered(None)),
                }
            }
        }
    }
}

/// A failure as the caller of a report is told it.
pub trait ReportFailing {
    fn report_failure(self) -> ReportFailure;
}

/// The Memory's own text, of a read or a commit it could not make.
impl ReportFailing for Diagnostic {
    fn report_failure(self) -> ReportFailure {
        ReportFailure::MemoryFault(MemoryFault::EngineFailed(self))
    }
}

/// A fold refused for a session never registered is told as such; any
/// other refusal is told as the fold refused it.
impl ReportFailing for FoldRefusal {
    fn report_failure(self) -> ReportFailure {
        match self {
            FoldRefusal::Unregistered(session) => ReportFailure::Unregistered(session),
            refusal => ReportFailure::FoldRefusal(refusal),
        }
    }
}

impl<Translator> Performing for HarnessNexus<Translator>
where
    FindRollout_Data: Carried<Translator, Outcome = RolloutFinding_Data>,
    ClaimIdentity_Data: Carried<Translator, Outcome = IdentityClaim_Data>,
    Watch: Carried<Translator, Outcome = RolloutReading_Data>,
    FilePath: Carried<Translator, Outcome = RolloutIdentity_Data>,
{
    fn perform<N: Operable>(&self, input: N) -> Result<Performed, ReportFailure> {
        let (performed, attached) = {
            let _serial = self.serial.locked();
            // A discovery attaches a rollout; only that is read again at once.
            let (batch, attached, unobserved_option) = match self.attempt(input)? {
                Outcome::Reported(batch) | Outcome::Read(batch) => (batch, None, None),
                Outcome::ReportedUnobserved(reported) => {
                    (reported.event_batch, None, Some(reported.unobserved))
                }
                Outcome::Discovered(Some(batch)) => {
                    let attached = match &batch.rollout_option {
                        Some(Rollout::Watch(watch)) => Some(watch.clone()),
                        _ => None,
                    };
                    (batch, attached, None)
                }
                Outcome::Discovered(None) => {
                    return Ok(Performed {
                        changed_vector: vec![],
                        unobserved_option: None,
                    });
                }
            };
            let record = self
                .store
                .recall(batch.session())
                .map_err(Diagnostic::report_failure)?;
            let plan = batch.fold(record).map_err(FoldRefusal::report_failure)?;
            let changes = self
                .store
                .commit(plan)
                .map_err(Diagnostic::report_failure)?;
            self.publish(changes.clone());
            (
                Performed {
                    changed_vector: changes,
                    unobserved_option,
                },
                attached,
            )
        };
        // A rollout just attached is read at once, from its start. The
        // attachment needs no emission, so it stays committed when the read
        // goes unobserved, which the rollout's next write tries again.
        match attached {
            Some(watch) => match self.perform(Operation::Reading(watch)) {
                Ok(read) => Ok(Performed {
                    changed_vector: [performed.changed_vector, read.changed_vector].concat(),
                    unobserved_option: performed.unobserved_option.or(read.unobserved_option),
                }),
                Err(ReportFailure::Unobserved(unobserved)) => Ok(Performed {
                    unobserved_option: Some(unobserved),
                    ..performed
                }),
                Err(failure) => Err(failure),
            },
            None => Ok(performed),
        }
    }
}

/// The observations publisher is made from Memory when the capacity is
/// first known, and each committed change is published to it.
impl<Translator> Observing for HarnessNexus<Translator> {
    fn publish(&self, changes: Vec<Changed>) {
        if let Some(publisher) = self.observations.locked().as_ref() {
            for change in changes {
                publisher.publish(change);
            }
        }
    }

    /// Called under the serial lock, so no commit falls between the
    /// snapshot and the publisher made from it.
    fn prepare(&self) -> Result<signal_codex_harness_nexus::SubscriberCapacity, ReportFailure> {
        let capacity = self
            .store
            .configuration()
            .map_err(Diagnostic::report_failure)?
            .subscriber_capacity_option
            .ok_or(ReportFailure::Unconfigured)?;
        let mut publisher = self.observations.locked();
        if publisher.is_none() {
            let state = Observations(
                self.store
                    .recall_all()
                    .map_err(Diagnostic::report_failure)?
                    .into_iter()
                    .map(|record| record.observed)
                    .collect(),
            );
            *publisher = Some(
                Publisher::create(state, Capacity(capacity.0))
                    .map_err(|_| ReportFailure::Unconfigured)?,
            );
        }
        Ok(capacity)
    }
}

impl<Translator> signal_codex_harness_nexus::Answering for HarnessNexus<Translator>
where
    FindRollout_Data: Carried<Translator, Outcome = RolloutFinding_Data>,
    ClaimIdentity_Data: Carried<Translator, Outcome = IdentityClaim_Data>,
    Watch: Carried<Translator, Outcome = RolloutReading_Data>,
    FilePath: Carried<Translator, Outcome = RolloutIdentity_Data>,
{
    /// The contract answers Reported for `Ok`; every other answer is the
    /// `Err` side, a report recorded though an emission went unobserved
    /// where its outcome was not needed among them.
    fn report(&self, hook: &Hook) -> Result<(), Output> {
        match self.perform(hook.clone()) {
            Ok(Performed {
                unobserved_option: None,
                ..
            }) => Ok(()),
            Ok(Performed {
                unobserved_option: Some(unobserved),
                ..
            }) => Err(Output::ReportedUnobserved(unobserved)),
            Err(failure) => Err(Output::ReportRefused(failure)),
        }
    }

    fn subscribe(&self) -> Result<signal::Stream<Observations, Changed>, Output> {
        let _serial = self.serial.locked();
        self.prepare().map_err(Output::ReportRefused)?;
        self.observations
            .locked()
            .as_ref()
            .map(Publishing::open)
            .ok_or(Output::ReportRefused(ReportFailure::Unconfigured))
    }
}

impl<Translator> meta_signal_codex_harness_nexus::Answering for HarnessNexus<Translator>
where
    Install_Data: Carried<Translator, Outcome = HomeInstalls>,
{
    /// Every setting is the Nexus's, the text budget among them: a budget
    /// within Signal's bounds is kept and shown in the readout, and one out of
    /// them is refused `InvalidTextBudget`. It bounds no parsing: nothing
    /// reads it yet (the living's xw0p), and ordinary and meta text are read
    /// within the bootstrap's limits.
    fn configure(&self, set: &Set) -> Result<Set, meta_signal_codex_harness_nexus::Output> {
        use meta_signal_codex_harness_nexus::Output as MetaOutput;
        if let Set::TextBudget(budget) = set
            && ValidTextBudget::try_from(&TextLimits {
                node_limit: NodeLimit(budget.node_limit.0),
                depth_limit: DepthLimit(budget.depth_limit.0),
            })
            .is_err()
        {
            return Err(MetaOutput::ConfigureRefused(
                ConfigurationRefusal::InvalidTextBudget(budget.clone()),
            ));
        }
        if let Set::SubscriberCapacity(capacity) = set
            && capacity.0 <= 0
        {
            return Err(MetaOutput::ConfigureRefused(
                ConfigurationRefusal::InvalidCapacity(*capacity),
            ));
        }
        if let Some(path) = set
            .paths()
            .into_iter()
            .find(|path| !path.0.starts_with('/'))
        {
            return Err(MetaOutput::ConfigureRefused(
                ConfigurationRefusal::InvalidPath(path),
            ));
        }
        let _serial = self.serial.locked();
        // A capacity takes effect on the open publishers before it is kept,
        // so a capacity they refuse is refused whole and never recorded.
        if let Set::SubscriberCapacity(capacity) = set {
            let refused = |_: CapacityRefusal| {
                MetaOutput::ConfigureRefused(ConfigurationRefusal::InvalidCapacity(*capacity))
            };
            if let Some(publisher) = self.observations.locked().as_mut() {
                publisher.resize(Capacity(capacity.0)).map_err(refused)?;
            }
            if let Some(publisher) = self.configurations.locked().as_mut() {
                publisher.resize(Capacity(capacity.0)).map_err(refused)?;
            }
        }
        if let Set::Hooks(_)
        | Set::RemoveHook(_)
        | Set::HookClient(_)
        | Set::CodexHomes(_)
        | Set::CodexExecutable(_) = set
        {
            return self
                .configure_hooks(set)
                .map_err(MetaOutput::ConfigureRefused);
        }
        // Sessions directories are watched before they are kept: one there
        // that cannot be watched is refused whole and never recorded, and
        // one not yet there is awaited.
        let mut sessions = self.sessions_watch.locked();
        let opened = match set {
            Set::SessionsDirectories(directories) => {
                Some(sessions.opened(directories).map_err(|unwatchable| {
                    MetaOutput::ConfigureRefused(ConfigurationRefusal::UnwatchableDirectory(
                        unwatchable,
                    ))
                })?)
            }
            _ => None,
        };
        if let Err(diagnostic) = self.store.configure(set.clone()) {
            return Err(MetaOutput::ConfigureRefused(
                ConfigurationRefusal::Unrecorded(meta_signal_codex_harness_nexus::Diagnostic(
                    diagnostic.0,
                )),
            ));
        }
        let configurations = self.configurations.locked();
        if let Some(publisher) = configurations.as_ref() {
            publisher.publish(ConfigurationChange::Set(set.clone()));
        }
        if let Some(watch) = opened {
            sessions.replaced(watch);
            if let Some(publisher) = configurations.as_ref() {
                publisher.publish(ConfigurationChange::AwaitedDirectories(sessions.awaited()));
            }
        }
        Ok(set.clone())
    }

    fn subscribe(
        &self,
    ) -> Result<
        signal::Stream<ConfigurationReadout, ConfigurationChange>,
        meta_signal_codex_harness_nexus::Output,
    > {
        use meta_signal_codex_harness_nexus::Output as MetaOutput;
        let _serial = self.serial.locked();
        let configuration = self.store.configuration().map_err(|diagnostic| {
            MetaOutput::ConfigureRefused(ConfigurationRefusal::Unrecorded(
                meta_signal_codex_harness_nexus::Diagnostic(diagnostic.0),
            ))
        })?;
        let capacity =
            configuration
                .subscriber_capacity_option
                .ok_or(MetaOutput::ConfigureRefused(
                    ConfigurationRefusal::CapacityUnset,
                ))?;
        let hooks = self.store.hooks().map_err(|diagnostic| {
            MetaOutput::ConfigureRefused(ConfigurationRefusal::Unrecorded(
                meta_signal_codex_harness_nexus::Diagnostic(diagnostic.0),
            ))
        })?;
        let sessions = self.sessions_watch.locked();
        let mut publisher = self.configurations.locked();
        if publisher.is_none() {
            let readout = ConfigurationReadout {
                configuration,
                hook_configuration: hooks.hook_configuration,
                awaited_directories: sessions.awaited(),
                installations: hooks.installations,
            };
            *publisher = Some(
                Publisher::create(readout, Capacity(capacity.0)).map_err(|_| {
                    MetaOutput::ConfigureRefused(ConfigurationRefusal::InvalidCapacity(capacity))
                })?,
            );
        }
        publisher
            .as_ref()
            .map(Publishing::open)
            .ok_or(MetaOutput::ConfigureRefused(
                ConfigurationRefusal::CapacityUnset,
            ))
    }
}

/// The paths a configuration value names, each to be absolute.
impl NamingPaths for Set {
    fn paths(&self) -> Vec<FilePath> {
        match self {
            Set::TextBudget(_) => vec![],
            Set::FlowsRoot(root) => vec![FilePath(root.0.clone())],
            Set::IdentityProducer(producer) => vec![FilePath(producer.0.clone())],
            Set::SessionsDirectories(directories) => directories.0.clone(),
            Set::ThreadDatabases(databases) => databases.0.clone(),
            Set::SubscriberCapacity(_) => vec![],
            Set::Hooks(_) | Set::RemoveHook(_) => vec![],
            Set::HookClient(client) => vec![FilePath(client.0.clone())],
            Set::CodexHomes(homes) => homes.0.clone(),
            Set::CodexExecutable(codex) => vec![FilePath(codex.0.clone())],
        }
    }
}
