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
pub struct ThreadStart {
    pub server: super::signal::Server,
    pub directory: capsule::signal::Directory,
    pub model: capsule::signal::Model,
    pub model_id: capsule::signal::ModelId,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct ThreadUnload {
    pub server: super::signal::Server,
    pub session_id: harness::SessionId,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct ThreadResume {
    pub server: super::signal::Server,
    pub session_id: harness::SessionId,
    pub model: capsule::signal::Model,
    pub model_id: capsule::signal::ModelId,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct ThreadArchive {
    pub server: super::signal::Server,
    pub session_id: harness::SessionId,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct LoadedList {
    pub server: super::signal::Server,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct TurnStart {
    pub server: super::signal::Server,
    pub session_id: harness::SessionId,
    pub message: message::signal::Message,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct TurnInterrupt {
    pub server: super::signal::Server,
    pub session_id: harness::SessionId,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct RateLimitsRead {
    pub server: super::signal::Server,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct ResetConsume {
    pub server: super::signal::Server,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Follow {
    pub transcripts: harness::Transcripts,
    pub session_id: harness::SessionId,
    pub offset: harness::Offset,
    pub milliseconds: capsule::signal::Milliseconds,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Emission {
    ThreadStart(ThreadStart),
    ThreadUnload(ThreadUnload),
    ThreadResume(ThreadResume),
    ThreadArchive(ThreadArchive),
    LoadedList(LoadedList),
    TurnStart(TurnStart),
    TurnInterrupt(TurnInterrupt),
    RateLimitsRead(RateLimitsRead),
    ResetConsume(ResetConsume),
    Follow(Follow),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Starting_Data {
    Started(harness::SessionId),
    Unstarted(i64),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Stopping_Data {
    Stopped,
    Unstopped(i64),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Resuming_Data {
    Resumed,
    Unresumed(i64),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Ending_Data {
    Ended,
    Unended(i64),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Listing_Data {
    Loaded(alloc::vec::Vec<harness::SessionId>),
    Unlisted(i64),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Sending_Data {
    Sent,
    Unsent(i64),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Interrupting_Data {
    Interrupted,
    Uninterrupted(i64),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Metering_Data {
    Metered(super::signal::Quota),
    Unmetered(i64),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Redeeming_Data {
    Redeemed,
    Unredeemable,
    Unredeemed(i64),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Following_Data_Followed_Data {
    pub event_vector: alloc::vec::Vec<harness::Event>,
    pub offset: harness::Offset,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Following_Data {
    Followed(Following_Data_Followed_Data),
    Quiet,
    Unfollowed(i64),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Outcome {
    Starting(Starting_Data),
    Stopping(Stopping_Data),
    Resuming(Resuming_Data),
    Ending(Ending_Data),
    Listing(Listing_Data),
    Sending(Sending_Data),
    Interrupting(Interrupting_Data),
    Metering(Metering_Data),
    Redeeming(Redeeming_Data),
    Following(Following_Data),
}
#[rustfmt::skip]
pub trait Emitted {
    type Outcome;
}
#[rustfmt::skip]
impl Emitted for ThreadStart {
    type Outcome = Starting_Data;
}
#[rustfmt::skip]
impl Emitted for ThreadUnload {
    type Outcome = Stopping_Data;
}
#[rustfmt::skip]
impl Emitted for ThreadResume {
    type Outcome = Resuming_Data;
}
#[rustfmt::skip]
impl Emitted for ThreadArchive {
    type Outcome = Ending_Data;
}
#[rustfmt::skip]
impl Emitted for LoadedList {
    type Outcome = Listing_Data;
}
#[rustfmt::skip]
impl Emitted for TurnStart {
    type Outcome = Sending_Data;
}
#[rustfmt::skip]
impl Emitted for TurnInterrupt {
    type Outcome = Interrupting_Data;
}
#[rustfmt::skip]
impl Emitted for RateLimitsRead {
    type Outcome = Metering_Data;
}
#[rustfmt::skip]
impl Emitted for ResetConsume {
    type Outcome = Redeeming_Data;
}
#[rustfmt::skip]
impl Emitted for Follow {
    type Outcome = Following_Data;
}
#[rustfmt::skip]
impl ::signal::Contracted for ThreadStart {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(226544342990507767i64),
        &[
            <super::signal::Server as ::signal::Contracted>::CONTRACT_DIGEST,
            <::capsule::signal::Directory as ::signal::Contracted>::CONTRACT_DIGEST,
            <::capsule::signal::Model as ::signal::Contracted>::CONTRACT_DIGEST,
            <::capsule::signal::ModelId as ::signal::Contracted>::CONTRACT_DIGEST,
        ],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for ThreadUnload {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-3383192344932385033i64),
        &[
            <super::signal::Server as ::signal::Contracted>::CONTRACT_DIGEST,
            <::harness::SessionId as ::signal::Contracted>::CONTRACT_DIGEST,
        ],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for ThreadResume {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-4394848018951849108i64),
        &[
            <super::signal::Server as ::signal::Contracted>::CONTRACT_DIGEST,
            <::harness::SessionId as ::signal::Contracted>::CONTRACT_DIGEST,
            <::capsule::signal::Model as ::signal::Contracted>::CONTRACT_DIGEST,
            <::capsule::signal::ModelId as ::signal::Contracted>::CONTRACT_DIGEST,
        ],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for ThreadArchive {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-6930275437598003564i64),
        &[
            <super::signal::Server as ::signal::Contracted>::CONTRACT_DIGEST,
            <::harness::SessionId as ::signal::Contracted>::CONTRACT_DIGEST,
        ],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for LoadedList {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(8825986686835105106i64),
        &[<super::signal::Server as ::signal::Contracted>::CONTRACT_DIGEST],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for TurnStart {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-7989950264617704274i64),
        &[
            <super::signal::Server as ::signal::Contracted>::CONTRACT_DIGEST,
            <::harness::SessionId as ::signal::Contracted>::CONTRACT_DIGEST,
            <::message::signal::Message as ::signal::Contracted>::CONTRACT_DIGEST,
        ],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for TurnInterrupt {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-8676703483011670476i64),
        &[
            <super::signal::Server as ::signal::Contracted>::CONTRACT_DIGEST,
            <::harness::SessionId as ::signal::Contracted>::CONTRACT_DIGEST,
        ],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for RateLimitsRead {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(7283680394094556437i64),
        &[<super::signal::Server as ::signal::Contracted>::CONTRACT_DIGEST],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for ResetConsume {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-2049103677298733452i64),
        &[<super::signal::Server as ::signal::Contracted>::CONTRACT_DIGEST],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for Follow {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-5556081374359681022i64),
        &[
            <::harness::Transcripts as ::signal::Contracted>::CONTRACT_DIGEST,
            <::harness::SessionId as ::signal::Contracted>::CONTRACT_DIGEST,
            <::harness::Offset as ::signal::Contracted>::CONTRACT_DIGEST,
            <::capsule::signal::Milliseconds as ::signal::Contracted>::CONTRACT_DIGEST,
        ],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for Emission {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-7979554422893576197i64),
        &[
            <ThreadStart as ::signal::Contracted>::CONTRACT_DIGEST,
            <ThreadUnload as ::signal::Contracted>::CONTRACT_DIGEST,
            <ThreadResume as ::signal::Contracted>::CONTRACT_DIGEST,
            <ThreadArchive as ::signal::Contracted>::CONTRACT_DIGEST,
            <LoadedList as ::signal::Contracted>::CONTRACT_DIGEST,
            <TurnStart as ::signal::Contracted>::CONTRACT_DIGEST,
            <TurnInterrupt as ::signal::Contracted>::CONTRACT_DIGEST,
            <RateLimitsRead as ::signal::Contracted>::CONTRACT_DIGEST,
            <ResetConsume as ::signal::Contracted>::CONTRACT_DIGEST,
            <Follow as ::signal::Contracted>::CONTRACT_DIGEST,
        ],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for Outcome {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-6477035541327725608i64),
        &[
            <::harness::SessionId as ::signal::Contracted>::CONTRACT_DIGEST,
            <::harness::SessionId as ::signal::Contracted>::CONTRACT_DIGEST,
            <super::signal::Quota as ::signal::Contracted>::CONTRACT_DIGEST,
            <::harness::Event as ::signal::Contracted>::CONTRACT_DIGEST,
            <::harness::Offset as ::signal::Contracted>::CONTRACT_DIGEST,
        ],
    );
}
