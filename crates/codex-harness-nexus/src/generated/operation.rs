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
pub struct EventBatch {
    pub session_id: harness::SessionId,
    pub flow_id: flow::FlowId,
    pub observation_vector: alloc::vec::Vec<signal_codex_harness_nexus::Observation>,
    pub rollout_option: core::option::Option<super::memory::Rollout>,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Operation {
    Reporting(signal_codex_harness_nexus::Hook),
    Reading(super::memory::Watch),
    Discovering(harness::FilePath),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct ReportedUnobserved_Data {
    pub event_batch: EventBatch,
    pub unobserved: nexus::Unobserved,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Outcome {
    Reported(EventBatch),
    Read(EventBatch),
    Discovered(core::option::Option<EventBatch>),
    ReportedUnobserved(ReportedUnobserved_Data),
}
