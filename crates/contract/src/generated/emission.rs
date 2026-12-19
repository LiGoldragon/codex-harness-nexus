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
pub struct ThreadStart_Data {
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
pub struct ThreadUnload_Data {
    pub server: super::signal::Server,
    pub session_id: harness::SessionId,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct ThreadResume_Data {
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
pub struct ThreadArchive_Data {
    pub server: super::signal::Server,
    pub session_id: harness::SessionId,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct LoadedList_Data {
    pub server: super::signal::Server,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct TurnStart_Data {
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
pub struct TurnInterrupt_Data {
    pub server: super::signal::Server,
    pub session_id: harness::SessionId,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct RateLimitsRead_Data {
    pub server: super::signal::Server,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct ResetConsume_Data {
    pub server: super::signal::Server,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Follow_Data {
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
    ThreadStart(ThreadStart_Data),
    ThreadUnload(ThreadUnload_Data),
    ThreadResume(ThreadResume_Data),
    ThreadArchive(ThreadArchive_Data),
    LoadedList(LoadedList_Data),
    TurnStart(TurnStart_Data),
    TurnInterrupt(TurnInterrupt_Data),
    RateLimitsRead(RateLimitsRead_Data),
    ResetConsume(ResetConsume_Data),
    Follow(Follow_Data),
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
impl Emitted for ThreadStart_Data {
    type Outcome = Starting_Data;
}
#[rustfmt::skip]
impl Emitted for ThreadUnload_Data {
    type Outcome = Stopping_Data;
}
#[rustfmt::skip]
impl Emitted for ThreadResume_Data {
    type Outcome = Resuming_Data;
}
#[rustfmt::skip]
impl Emitted for ThreadArchive_Data {
    type Outcome = Ending_Data;
}
#[rustfmt::skip]
impl Emitted for LoadedList_Data {
    type Outcome = Listing_Data;
}
#[rustfmt::skip]
impl Emitted for TurnStart_Data {
    type Outcome = Sending_Data;
}
#[rustfmt::skip]
impl Emitted for TurnInterrupt_Data {
    type Outcome = Interrupting_Data;
}
#[rustfmt::skip]
impl Emitted for RateLimitsRead_Data {
    type Outcome = Metering_Data;
}
#[rustfmt::skip]
impl Emitted for ResetConsume_Data {
    type Outcome = Redeeming_Data;
}
#[rustfmt::skip]
impl Emitted for Follow_Data {
    type Outcome = Following_Data;
}
