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
pub struct HookPayload(pub alloc::string::String);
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
