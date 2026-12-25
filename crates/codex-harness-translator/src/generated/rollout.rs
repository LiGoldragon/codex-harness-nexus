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
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct RowText(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for RowText {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Row {
    TaskStarted,
    TokenCount(core::option::Option<harness::Tokens>),
    TaskComplete(core::option::Option<harness::Response>),
    TurnAborted,
    Other,
}
#[rustfmt::skip]
pub trait Interpretable {
    fn row(&self) -> core::result::Result<Row, signal_codex_harness_nexus::ParseFailure>;
}
#[rustfmt::skip]
const _: () = {
    fn assert_row_observable<T: harness::Observable>() {}
    let _ = assert_row_observable::<Row>;
};
#[rustfmt::skip]
const _: () = {
    fn assert_rowtext_interpretable<T: Interpretable>() {}
    let _ = assert_rowtext_interpretable::<RowText>;
};
#[rustfmt::skip]
pub const DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
    ::signal::ContractDigest(-3357243195949292573i64),
    &[::harness::DIGEST, ::signal_codex_harness_nexus::DIGEST],
);
