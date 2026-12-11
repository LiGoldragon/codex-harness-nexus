#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    unused_extern_crates,
    clippy::type_complexity
)]
#[rustfmt::skip]
extern crate alloc;
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct ReadyConfiguration {
    pub flows_root: meta_signal_codex_harness_nexus::FlowsRoot,
    pub identity_producer: meta_signal_codex_harness_nexus::IdentityProducer,
    pub sessions_directories: meta_signal_codex_harness_nexus::SessionsDirectories,
    pub thread_databases: meta_signal_codex_harness_nexus::ThreadDatabases,
    pub capacity: meta_signal_codex_harness_nexus::Capacity,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Performed {
    pub changed_vector: alloc::vec::Vec<signal_codex_harness_nexus::Changed>,
    pub unobserved_option: core::option::Option<nexus::Unobserved>,
}
#[rustfmt::skip]
pub trait Sessional {
    fn session(&self) -> harness::SessionId;
}
#[rustfmt::skip]
pub trait Operable {
    fn operation(&self) -> super::operation::Operation;
}
#[rustfmt::skip]
pub trait Planned {
    fn plan(&self) -> super::folding::FoldPlan;
}
#[rustfmt::skip]
pub trait Keepable {
    fn kept(&self) -> super::memory::StoredHooks;
}
#[rustfmt::skip]
pub trait Settable {
    fn setting(&self) -> meta_signal_codex_harness_nexus::Set;
}
#[rustfmt::skip]
pub trait Readying {
    fn ready(&self) -> core::option::Option<ReadyConfiguration>;
}
#[rustfmt::skip]
pub trait NamingPaths {
    fn paths(&self) -> alloc::vec::Vec<harness::FilePath>;
}
#[rustfmt::skip]
pub trait Observing {
    fn publish(&self, input: alloc::vec::Vec<signal_codex_harness_nexus::Changed>);
    fn prepare(
        &self,
    ) -> core::result::Result<
        meta_signal_codex_harness_nexus::Capacity,
        signal_codex_harness_nexus::ReportFailure,
    >;
}
#[rustfmt::skip]
pub trait Attempting {
    fn attempt<N: Operable>(
        &self,
        input: N,
    ) -> core::result::Result<
        super::operation::Outcome,
        signal_codex_harness_nexus::ReportFailure,
    >;
}
#[rustfmt::skip]
pub trait Performing {
    fn perform<N: Operable>(
        &self,
        input: N,
    ) -> core::result::Result<Performed, signal_codex_harness_nexus::ReportFailure>;
}
#[rustfmt::skip]
pub trait Waking {
    fn startup(
        &self,
    ) -> core::result::Result<
        alloc::vec::Vec<super::operation::Operation>,
        signal_codex_harness_nexus::ReportFailure,
    >;
    fn woken(
        &self,
        input: alloc::vec::Vec<harness::FilePath>,
    ) -> core::result::Result<
        alloc::vec::Vec<super::operation::Operation>,
        signal_codex_harness_nexus::ReportFailure,
    >;
}
#[rustfmt::skip]
pub trait Remembering {
    fn recall<N: Sessional>(
        &self,
        input: N,
    ) -> core::result::Result<
        core::option::Option<super::memory::SessionRecord>,
        signal_codex_harness_nexus::Diagnostic,
    >;
    fn recall_all(
        &self,
    ) -> core::result::Result<
        alloc::vec::Vec<super::memory::SessionRecord>,
        signal_codex_harness_nexus::Diagnostic,
    >;
    fn commit<N: Planned>(
        &self,
        input: N,
    ) -> core::result::Result<
        alloc::vec::Vec<signal_codex_harness_nexus::Changed>,
        signal_codex_harness_nexus::Diagnostic,
    >;
    fn configuration(
        &self,
    ) -> core::result::Result<
        meta_signal_codex_harness_nexus::Configuration,
        signal_codex_harness_nexus::Diagnostic,
    >;
    fn configure<N: Settable>(
        &self,
        input: N,
    ) -> core::result::Result<
        meta_signal_codex_harness_nexus::Configuration,
        signal_codex_harness_nexus::Diagnostic,
    >;
    fn hooks(
        &self,
    ) -> core::result::Result<
        super::memory::StoredHooks,
        signal_codex_harness_nexus::Diagnostic,
    >;
    fn keep_hooks<N: Keepable>(
        &self,
        input: N,
    ) -> core::result::Result<
        super::memory::StoredHooks,
        signal_codex_harness_nexus::Diagnostic,
    >;
}
#[rustfmt::skip]
const _: () = {
    fn assert_operation_operable<T: Operable>() {}
    let _ = assert_operation_operable::<super::operation::Operation>;
};
#[rustfmt::skip]
const _: () = {
    fn assert_hook_operable<T: Operable>() {}
    let _ = assert_hook_operable::<signal_codex_harness_nexus::Hook>;
    fn assert_hook_sessional<T: Sessional>() {}
    let _ = assert_hook_sessional::<signal_codex_harness_nexus::Hook>;
};
#[rustfmt::skip]
const _: () = {
    fn assert_eventbatch_sessional<T: Sessional>() {}
    let _ = assert_eventbatch_sessional::<super::operation::EventBatch>;
};
#[rustfmt::skip]
const _: () = {
    fn assert_foldplan_planned<T: Planned>() {}
    let _ = assert_foldplan_planned::<super::folding::FoldPlan>;
};
#[rustfmt::skip]
const _: () = {
    fn assert_storedhooks_keepable<T: Keepable>() {}
    let _ = assert_storedhooks_keepable::<super::memory::StoredHooks>;
};
#[rustfmt::skip]
const _: () = {
    fn assert_set_settable<T: Settable>() {}
    let _ = assert_set_settable::<meta_signal_codex_harness_nexus::Set>;
    fn assert_set_namingpaths<T: NamingPaths>() {}
    let _ = assert_set_namingpaths::<meta_signal_codex_harness_nexus::Set>;
};
#[rustfmt::skip]
const _: () = {
    fn assert_configuration_readying<T: Readying>() {}
    let _ = assert_configuration_readying::<
        meta_signal_codex_harness_nexus::Configuration,
    >;
};
