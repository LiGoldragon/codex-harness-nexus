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
pub struct HookPayload(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for HookPayload {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
pub trait HookInterpretable {
    fn hook(
        &self,
    ) -> core::result::Result<
        signal_codex_harness_nexus::Hook,
        signal_codex_harness_nexus::ParseFailure,
    >;
}
#[rustfmt::skip]
const _: () = {
    fn assert_hookpayload_hookinterpretable<T: HookInterpretable>() {}
    let _ = assert_hookpayload_hookinterpretable::<HookPayload>;
};
#[rustfmt::skip]
pub const DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
    ::signal::ContractDigest(1891215755947487908i64),
    &[::signal_codex_harness_nexus::DIGEST],
);
