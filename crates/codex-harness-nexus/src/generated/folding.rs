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
pub enum SessionChange {
    Registered(crate::SessionRecord),
    Updated(crate::SessionRecord),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct FoldPlan {
    pub session_change: SessionChange,
    pub malformed_record_vector: alloc::vec::Vec<crate::MalformedRecord>,
    pub changed_vector: alloc::vec::Vec<signal_codex_harness_nexus::Changed>,
}
#[rustfmt::skip]
pub trait Folding {
    fn fold(
        &self,
        input: core::option::Option<crate::SessionRecord>,
    ) -> core::result::Result<FoldPlan, signal_codex_harness_nexus::FoldRefusal>;
}
#[rustfmt::skip]
const _: () = {
    fn assert_eventbatch_folding<T: Folding>() {}
    let _ = assert_eventbatch_folding::<super::operation::EventBatch>;
};
#[rustfmt::skip]
pub const DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
    ::signal::ContractDigest(-6203288481372246910i64),
    &[super::operation::DIGEST, ::signal_codex_harness_nexus::DIGEST],
);
