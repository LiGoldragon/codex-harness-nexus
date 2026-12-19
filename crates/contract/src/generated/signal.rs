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
pub struct Socket(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for Socket {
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
pub struct Server {
    pub socket: Socket,
    pub milliseconds: capsule::signal::Milliseconds,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Presence {
    Up,
    Down,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Observed {
    pub session_id: harness::SessionId,
    pub thread_name: loom::ThreadName,
    pub model: capsule::signal::Model,
    pub state: harness::State,
    pub tokens: harness::Tokens,
    pub presence: Presence,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Minutes(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Percent(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct ResetsAt(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Credits(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Window {
    pub minutes: Minutes,
    pub percent: Percent,
    pub resets_at: ResetsAt,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Quota {
    pub window_vector: alloc::vec::Vec<Window>,
    pub credits: Credits,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Start_Data {
    pub thread_name: loom::ThreadName,
    pub model: capsule::signal::Model,
    pub directory: capsule::signal::Directory,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Adopt_Data {
    pub session_id: harness::SessionId,
    pub thread_name: loom::ThreadName,
    pub model: capsule::signal::Model,
    pub directory: capsule::signal::Directory,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Send_Data {
    pub session_id: harness::SessionId,
    pub message: message::signal::Message,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Input {
    Start(Start_Data),
    Adopt(Adopt_Data),
    Stop(harness::SessionId),
    Resume(harness::SessionId),
    HarnessReset(harness::SessionId),
    End(harness::SessionId),
    List,
    Subscribe,
    Send(Send_Data),
    Interrupt(harness::SessionId),
    Meter,
    Redeem,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Failed_Data {
    pub session_id: harness::SessionId,
    pub failure: harness::Failure,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Output {
    Started(harness::SessionId),
    Adopted,
    Stopped,
    Resumed,
    Reset,
    Ended,
    Listed(alloc::vec::Vec<Observed>),
    Subscribed(alloc::vec::Vec<Observed>),
    Sent,
    Interrupted,
    Metered(Quota),
    Redeemed,
    Changed(Observed),
    Failed(Failed_Data),
    Unknown,
    Down,
    Unlaunchable,
    Unredeemable,
    Refused(i64),
    Unobserved(nexus::Unobserved),
}
#[rustfmt::skip]
#[allow(clippy::result_large_err, clippy::ptr_arg, clippy::borrowed_box)]
pub trait Answering {
    fn start(
        &self,
        start: &Start_Data,
    ) -> core::result::Result<harness::SessionId, Output>;
    fn adopt(&self, adopt: &Adopt_Data) -> core::result::Result<(), Output>;
    fn stop(&self, session_id: &harness::SessionId) -> core::result::Result<(), Output>;
    fn resume(
        &self,
        session_id: &harness::SessionId,
    ) -> core::result::Result<(), Output>;
    fn harness_reset(
        &self,
        session_id: &harness::SessionId,
    ) -> core::result::Result<(), Output>;
    fn end(&self, session_id: &harness::SessionId) -> core::result::Result<(), Output>;
    fn list(&self) -> core::result::Result<alloc::vec::Vec<Observed>, Output>;
    fn subscribe(&self) -> core::result::Result<alloc::vec::Vec<Observed>, Output>;
    fn send(&self, send: &Send_Data) -> core::result::Result<(), Output>;
    fn interrupt(
        &self,
        session_id: &harness::SessionId,
    ) -> core::result::Result<(), Output>;
    fn meter(&self) -> core::result::Result<Quota, Output>;
    fn redeem(&self) -> core::result::Result<(), Output>;
}
#[rustfmt::skip]
pub trait Answerable {
    type Answer;
    fn answer<Nexus: Answering>(&self, nexus: &Nexus) -> Self::Answer;
}
#[rustfmt::skip]
impl Answerable for Input {
    type Answer = Output;
    fn answer<Nexus: Answering>(&self, nexus: &Nexus) -> Output {
        match self {
            Input::Start(carried) => {
                nexus.start(carried).map_or_else(|refusal| refusal, Output::Started)
            }
            Input::Adopt(carried) => {
                nexus.adopt(carried).map_or_else(|refusal| refusal, |()| Output::Adopted)
            }
            Input::Stop(carried) => {
                nexus.stop(carried).map_or_else(|refusal| refusal, |()| Output::Stopped)
            }
            Input::Resume(carried) => {
                nexus
                    .resume(carried)
                    .map_or_else(|refusal| refusal, |()| Output::Resumed)
            }
            Input::HarnessReset(carried) => {
                nexus
                    .harness_reset(carried)
                    .map_or_else(|refusal| refusal, |()| Output::Reset)
            }
            Input::End(carried) => {
                nexus.end(carried).map_or_else(|refusal| refusal, |()| Output::Ended)
            }
            Input::List => nexus.list().map_or_else(|refusal| refusal, Output::Listed),
            Input::Subscribe => {
                nexus.subscribe().map_or_else(|refusal| refusal, Output::Subscribed)
            }
            Input::Send(carried) => {
                nexus.send(carried).map_or_else(|refusal| refusal, |()| Output::Sent)
            }
            Input::Interrupt(carried) => {
                nexus
                    .interrupt(carried)
                    .map_or_else(|refusal| refusal, |()| Output::Interrupted)
            }
            Input::Meter => nexus.meter().map_or_else(|refusal| refusal, Output::Metered),
            Input::Redeem => {
                nexus.redeem().map_or_else(|refusal| refusal, |()| Output::Redeemed)
            }
        }
    }
}
#[rustfmt::skip]
impl ::signal::Contracted for Socket {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-5165514441383458104i64),
        &[],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for Server {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-7600383202536359696i64),
        &[
            <Socket as ::signal::Contracted>::CONTRACT_DIGEST,
            <::capsule::signal::Milliseconds as ::signal::Contracted>::CONTRACT_DIGEST,
        ],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for Presence {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-201332320657320256i64),
        &[],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for Observed {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(8646916616819318555i64),
        &[
            <::harness::SessionId as ::signal::Contracted>::CONTRACT_DIGEST,
            <::loom::ThreadName as ::signal::Contracted>::CONTRACT_DIGEST,
            <::capsule::signal::Model as ::signal::Contracted>::CONTRACT_DIGEST,
            <::harness::State as ::signal::Contracted>::CONTRACT_DIGEST,
            <::harness::Tokens as ::signal::Contracted>::CONTRACT_DIGEST,
            <Presence as ::signal::Contracted>::CONTRACT_DIGEST,
        ],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for Minutes {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(4864472980097515607i64),
        &[],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for Percent {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-9209282208571555913i64),
        &[],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for ResetsAt {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(5050824266364863749i64),
        &[],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for Credits {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-4573355155892088990i64),
        &[],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for Window {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-1487920466046598199i64),
        &[
            <Minutes as ::signal::Contracted>::CONTRACT_DIGEST,
            <Percent as ::signal::Contracted>::CONTRACT_DIGEST,
            <ResetsAt as ::signal::Contracted>::CONTRACT_DIGEST,
        ],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for Quota {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-7801265580020149239i64),
        &[
            <Window as ::signal::Contracted>::CONTRACT_DIGEST,
            <Credits as ::signal::Contracted>::CONTRACT_DIGEST,
        ],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for Input {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(3639345579779455865i64),
        &[
            <::loom::ThreadName as ::signal::Contracted>::CONTRACT_DIGEST,
            <::capsule::signal::Model as ::signal::Contracted>::CONTRACT_DIGEST,
            <::capsule::signal::Directory as ::signal::Contracted>::CONTRACT_DIGEST,
            <::harness::SessionId as ::signal::Contracted>::CONTRACT_DIGEST,
            <::loom::ThreadName as ::signal::Contracted>::CONTRACT_DIGEST,
            <::capsule::signal::Model as ::signal::Contracted>::CONTRACT_DIGEST,
            <::capsule::signal::Directory as ::signal::Contracted>::CONTRACT_DIGEST,
            <::harness::SessionId as ::signal::Contracted>::CONTRACT_DIGEST,
            <::harness::SessionId as ::signal::Contracted>::CONTRACT_DIGEST,
            <::harness::SessionId as ::signal::Contracted>::CONTRACT_DIGEST,
            <::harness::SessionId as ::signal::Contracted>::CONTRACT_DIGEST,
            <::harness::SessionId as ::signal::Contracted>::CONTRACT_DIGEST,
            <::message::signal::Message as ::signal::Contracted>::CONTRACT_DIGEST,
            <::harness::SessionId as ::signal::Contracted>::CONTRACT_DIGEST,
        ],
    );
}
#[rustfmt::skip]
impl ::signal::Greeting for Input {
    const GREETING: ::signal::ContractDigest = ::signal::Handshake::composed(
        <Input as ::signal::Contracted>::CONTRACT_DIGEST,
        &[<Output as ::signal::Contracted>::CONTRACT_DIGEST],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for Output {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(1722617059731700483i64),
        &[
            <::harness::SessionId as ::signal::Contracted>::CONTRACT_DIGEST,
            <Observed as ::signal::Contracted>::CONTRACT_DIGEST,
            <Observed as ::signal::Contracted>::CONTRACT_DIGEST,
            <Quota as ::signal::Contracted>::CONTRACT_DIGEST,
            <Observed as ::signal::Contracted>::CONTRACT_DIGEST,
            <::harness::SessionId as ::signal::Contracted>::CONTRACT_DIGEST,
            <::harness::Failure as ::signal::Contracted>::CONTRACT_DIGEST,
            <::nexus::Unobserved as ::signal::Contracted>::CONTRACT_DIGEST,
        ],
    );
}
