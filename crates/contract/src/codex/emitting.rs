//! Each emission, made of the connection and the rollout, and turned into the
//! outcome the Nexus matches on. What Codex answered is read into a type of
//! this module's own, turned into the outcome, and dropped.

use super::connection::{Calls, Connection, Failure, CLIENT};
use super::rollout;
use crate::emission::{
    Emission, Emitted, Ending_Data, Follow_Data, Following_Data, Following_Data_Followed_Data,
    Interrupting_Data, Listing_Data, LoadedList_Data, Metering_Data, Outcome, RateLimitsRead_Data,
    Redeeming_Data, ResetConsume_Data, Resuming_Data, Sending_Data, Starting_Data, Stopping_Data,
    ThreadArchive_Data, ThreadResume_Data, ThreadStart_Data, ThreadUnload_Data, TurnInterrupt_Data,
    TurnStart_Data,
};
use crate::signal::{Credits, Minutes, Percent, Quota, ResetsAt, Window};
use capsule::effort::CODEX_EFFORT_CONFIGURATION_KEY;
use capsule::signal::Model;
use harness::SessionId;
use nexus::Unobserved;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use shared_translator::encode;
use std::os::fd::AsFd;
use std::sync::atomic::{AtomicU64, Ordering};
use translator_contract::Emittable;

/// The approval policy every thread is begun and brought up under: Codex
/// asks nothing of it, so no turn waits on an approval.
const NEVER_ASK: &str = "never";

/// What a thread is begun or brought up with, beside what names it: its
/// model, its effort as the configuration Codex reads it from, and an
/// approval policy that asks nothing. The effort's word and the key Codex
/// reads it under are the Capsule's, written there alone.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ThreadSettings<'a> {
    model: &'a str,
    config: Map<String, Value>,
    approval_policy: &'static str,
}

impl<'a> ThreadSettings<'a> {
    fn of(model: &Model, model_id: &'a str) -> Self {
        let mut config = Map::new();
        config.insert(
            CODEX_EFFORT_CONFIGURATION_KEY.to_owned(),
            Value::from(model.effort_word()),
        );
        Self {
            model: model_id,
            config,
            approval_policy: NEVER_ASK,
        }
    }
}

/// A thread begun in a directory.
#[derive(Serialize)]
struct InDirectory<'a> {
    cwd: &'a str,
    #[serde(flatten)]
    settings: ThreadSettings<'a>,
}

/// The params of a call about one thread: its id, and what else the call
/// carries.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct OnThread<'a, Rest> {
    thread_id: &'a str,
    #[serde(flatten)]
    rest: Rest,
}

impl<'a> OnThread<'a, Alone> {
    /// The params of a call that carries nothing but the thread.
    fn alone(thread_id: &'a str) -> Self {
        Self {
            thread_id,
            rest: Alone {},
        }
    }
}

/// Nothing beside the thread.
#[derive(Serialize)]
struct Alone {}

/// A thread read with its turns.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct WithTurns {
    include_turns: bool,
}

/// One turn of a thread.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct OfTurn<'a> {
    turn_id: &'a str,
}

/// What a turn is begun with: one item of text.
#[derive(Serialize)]
struct TurnInput {
    input: [UserInput; 1],
}

#[derive(Serialize)]
#[serde(tag = "type", rename_all = "camelCase")]
enum UserInput {
    Text {
        text: String,
        text_elements: [Value; 0],
    },
}

/// One page of the loaded threads: the first has no cursor.
#[derive(Serialize)]
struct Page<'a> {
    #[serde(skip_serializing_if = "Option::is_none")]
    cursor: Option<&'a str>,
}

/// A reset credit consumed under a key of its own.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Idempotent {
    idempotency_key: String,
}

/// A call that carries no params at all.
type Nothing = ();

/// The outcome of a request Codex may have refused: its own, read from the
/// answer; its `Un…` with Codex's error code; or none.
fn ended<Outcome>(
    answer: Result<Value, Failure>,
    read: impl FnOnce(Value) -> Option<Outcome>,
    refused: impl FnOnce(i64) -> Outcome,
) -> Result<Outcome, Unobserved> {
    match answer {
        Ok(value) => read(value).ok_or(Unobserved::Unanswered),
        Err(Failure::Refused(code)) => Ok(refused(code)),
        Err(Failure::Unobserved(unobserved)) => Err(unobserved),
    }
}

/// An answer that carries nothing the outcome reads.
fn done<Outcome>(outcome: Outcome) -> impl FnOnce(Value) -> Option<Outcome> {
    move |_| Some(outcome)
}

#[derive(Deserialize)]
struct StartedThread {
    thread: ThreadIdentity,
}

#[derive(Deserialize)]
struct ThreadIdentity {
    id: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct LoadedThreads {
    data: Vec<String>,
    next_cursor: Option<String>,
}

#[derive(Deserialize)]
struct ReadThread {
    thread: ThreadTurns,
}

#[derive(Deserialize)]
struct ThreadTurns {
    #[serde(default)]
    turns: Vec<TurnStatus>,
}

#[derive(Deserialize)]
struct TurnStatus {
    id: String,
    status: String,
}

impl TurnStatus {
    const RUNNING: &'static str = "inProgress";

    fn running(&self) -> bool {
        self.status == Self::RUNNING
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Limits {
    rate_limits: Snapshot,
    rate_limit_reset_credits: Option<ResetCredits>,
}

#[derive(Deserialize)]
struct Snapshot {
    primary: Option<LimitWindow>,
    secondary: Option<LimitWindow>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct LimitWindow {
    used_percent: f64,
    window_duration_mins: Option<i64>,
    resets_at: Option<i64>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ResetCredits {
    available_count: i64,
}

impl LimitWindow {
    /// The window, when Codex says how long it is and when it resets.
    fn window(&self) -> Option<Window> {
        Some(Window {
            minutes: Minutes(self.window_duration_mins?),
            percent: Percent(self.used_percent.round() as i64),
            resets_at: ResetsAt(self.resets_at?),
        })
    }
}

impl Limits {
    fn quota(self) -> Quota {
        Quota {
            window_vector: [self.rate_limits.primary, self.rate_limits.secondary]
                .iter()
                .flatten()
                .filter_map(LimitWindow::window)
                .collect(),
            credits: Credits(
                self.rate_limit_reset_credits
                    .map_or(0, |credits| credits.available_count),
            ),
        }
    }
}

#[derive(Deserialize)]
struct Consumed {
    outcome: ConsumedOutcome,
}

/// Each outcome Codex answers a consume with, and one it is not known to.
#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
enum ConsumedOutcome {
    /// A credit was spent, and the windows reset.
    Reset,
    /// No window is due a reset.
    NothingToReset,
    /// No credit is there to spend.
    NoCredit,
    /// This attempt's key already spent one.
    AlreadyRedeemed,
    /// An outcome word this translator is not written for.
    #[serde(untagged)]
    Unknown(Value),
}

impl Consumed {
    /// What Codex's outcome is read as: a reset credit spent, now or by this
    /// attempt before, is Redeemed; none there, or none due, is
    /// Unredeemable, as Codex gives no code for it. An outcome word not
    /// known here is reported, and read as nothing: the call was made, and
    /// what it did is not known.
    fn redeeming(self) -> Option<Redeeming_Data> {
        match self.outcome {
            ConsumedOutcome::Reset | ConsumedOutcome::AlreadyRedeemed => {
                Some(Redeeming_Data::Redeemed)
            }
            ConsumedOutcome::NothingToReset | ConsumedOutcome::NoCredit => {
                Some(Redeeming_Data::Unredeemable)
            }
            ConsumedOutcome::Unknown(word) => {
                eprintln!(
                    "Codex Harness translator does not know the outcome {word} Codex answered a reset credit's consume with: it is unanswered"
                );
                None
            }
        }
    }
}

/// A key no earlier attempt carried: one attempt to redeem is one key.
fn idempotency_key() -> String {
    static LAST: AtomicU64 = AtomicU64::new(0);
    let nanoseconds = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_nanos());
    format!(
        "{CLIENT}-{}-{nanoseconds}-{}",
        std::process::id(),
        LAST.fetch_add(1, Ordering::Relaxed)
    )
}

/// The thread the answer of Codex to `thread/start` names.
fn started_thread(value: &Value) -> Option<String> {
    StartedThread::deserialize(value)
        .ok()
        .map(|started| started.thread.id)
}

/// What the answer of Codex to `thread/start` is read as.
fn started(value: Value) -> Option<Starting_Data> {
    started_thread(&value).map(|thread| Starting_Data::Started(SessionId(thread)))
}

impl Emittable for ThreadStart_Data {
    type Outcome = <Self as Emitted>::Outcome;

    fn emit(&self) -> Result<Starting_Data, Unobserved> {
        ended(
            Calls::to(&self.server).loading(
                "thread/start",
                InDirectory {
                    cwd: &self.directory.0,
                    settings: ThreadSettings::of(&self.model, &self.model_id.0),
                },
                started_thread,
            ),
            started,
            Starting_Data::Unstarted,
        )
    }
}

impl Emittable for ThreadUnload_Data {
    type Outcome = <Self as Emitted>::Outcome;

    fn emit(&self) -> Result<Stopping_Data, Unobserved> {
        ended(
            Calls::to(&self.server).letting_go(
                "thread/unsubscribe",
                OnThread::alone(&self.session_id.0),
                &self.session_id.0,
            ),
            done(Stopping_Data::Stopped),
            Stopping_Data::Unstopped,
        )
    }
}

impl Emittable for ThreadResume_Data {
    type Outcome = <Self as Emitted>::Outcome;

    fn emit(&self) -> Result<Resuming_Data, Unobserved> {
        ended(
            Calls::to(&self.server).loading(
                "thread/resume",
                OnThread {
                    thread_id: &self.session_id.0,
                    rest: ThreadSettings::of(&self.model, &self.model_id.0),
                },
                |_| Some(self.session_id.0.clone()),
            ),
            done(Resuming_Data::Resumed),
            Resuming_Data::Unresumed,
        )
    }
}

impl Emittable for ThreadArchive_Data {
    type Outcome = <Self as Emitted>::Outcome;

    fn emit(&self) -> Result<Ending_Data, Unobserved> {
        ended(
            Calls::to(&self.server).letting_go(
                "thread/archive",
                OnThread::alone(&self.session_id.0),
                &self.session_id.0,
            ),
            done(Ending_Data::Ended),
            Ending_Data::Unended,
        )
    }
}

impl LoadedList_Data {
    /// Every thread Codex lists loaded, page after page, every page within
    /// the emission's one time.
    fn loaded(&self) -> Result<Vec<SessionId>, Failure> {
        let calls = Calls::to(&self.server);
        let mut loaded = Vec::new();
        let mut cursor: Option<String> = None;
        loop {
            let page: LoadedThreads = serde_json::from_value(calls.request(
                "thread/loaded/list",
                Some(Page {
                    cursor: cursor.as_deref(),
                }),
            )?)
            .map_err(|_| Failure::unanswered())?;
            loaded.extend(page.data.into_iter().map(SessionId));
            match page.next_cursor {
                Some(next) => cursor = Some(next),
                None => return Ok(loaded),
            }
        }
    }
}

impl Emittable for LoadedList_Data {
    type Outcome = <Self as Emitted>::Outcome;

    fn emit(&self) -> Result<Listing_Data, Unobserved> {
        match self.loaded() {
            Ok(sessions) => Ok(Listing_Data::Loaded(sessions)),
            Err(Failure::Refused(code)) => Ok(Listing_Data::Unlisted(code)),
            Err(Failure::Unobserved(unobserved)) => Err(unobserved),
        }
    }
}

impl Emittable for TurnStart_Data {
    type Outcome = <Self as Emitted>::Outcome;

    fn emit(&self) -> Result<Sending_Data, Unobserved> {
        ended(
            Calls::to(&self.server).request(
                "turn/start",
                Some(OnThread {
                    thread_id: &self.session_id.0,
                    rest: TurnInput {
                        input: [UserInput::Text {
                            text: encode(&self.message),
                            text_elements: [],
                        }],
                    },
                }),
            ),
            done(Sending_Data::Sent),
            Sending_Data::Unsent,
        )
    }
}

impl TurnInterrupt_Data {
    /// The turn the thread is running, when it runs one.
    fn running(&self, calls: &Calls) -> Result<Option<String>, Failure> {
        let read: ReadThread = serde_json::from_value(calls.request(
            "thread/read",
            Some(OnThread {
                thread_id: &self.session_id.0,
                rest: WithTurns {
                    include_turns: true,
                },
            }),
        )?)
        .map_err(|_| Failure::unanswered())?;
        Ok(read
            .thread
            .turns
            .into_iter()
            .rev()
            .find(TurnStatus::running)
            .map(|turn| turn.id))
    }
}

impl Emittable for TurnInterrupt_Data {
    type Outcome = <Self as Emitted>::Outcome;

    /// A thread that runs no turn has none to interrupt, which is what an
    /// interrupt asks for. The read and the interrupt share the emission's
    /// one time.
    fn emit(&self) -> Result<Interrupting_Data, Unobserved> {
        let calls = Calls::to(&self.server);
        let running = match self.running(&calls) {
            Ok(running) => running,
            Err(Failure::Refused(code)) => return Ok(Interrupting_Data::Uninterrupted(code)),
            Err(Failure::Unobserved(unobserved)) => return Err(unobserved),
        };
        let Some(turn) = running else {
            return Ok(Interrupting_Data::Interrupted);
        };
        ended(
            calls.request(
                "turn/interrupt",
                Some(OnThread {
                    thread_id: &self.session_id.0,
                    rest: OfTurn { turn_id: &turn },
                }),
            ),
            done(Interrupting_Data::Interrupted),
            Interrupting_Data::Uninterrupted,
        )
    }
}

impl Emittable for RateLimitsRead_Data {
    type Outcome = <Self as Emitted>::Outcome;

    fn emit(&self) -> Result<Metering_Data, Unobserved> {
        ended(
            Calls::to(&self.server).request("account/rateLimits/read", None::<Nothing>),
            |value| {
                serde_json::from_value::<Limits>(value)
                    .ok()
                    .map(|limits| Metering_Data::Metered(limits.quota()))
            },
            Metering_Data::Unmetered,
        )
    }
}

impl Emittable for ResetConsume_Data {
    type Outcome = <Self as Emitted>::Outcome;

    /// A call Codex answered without spending a credit, because none was
    /// there or none was due, is `Unredeemable`; a refusal carries Codex's
    /// code; an outcome not known here is reported, and unanswered.
    fn emit(&self) -> Result<Redeeming_Data, Unobserved> {
        ended(
            Calls::to(&self.server).request(
                "account/rateLimitResetCredit/consume",
                Some(Idempotent {
                    idempotency_key: idempotency_key(),
                }),
            ),
            |value| {
                serde_json::from_value::<Consumed>(value)
                    .ok()
                    .and_then(Consumed::redeeming)
            },
            Redeeming_Data::Unredeemed,
        )
    }
}

impl Emittable for Follow_Data {
    type Outcome = <Self as Emitted>::Outcome;

    /// The rollout's rows after the offset, as events, waited for as long as
    /// the Follow's time: the time passing with no growth is `Quiet`. A
    /// rollout that cannot be read is `Unfollowed` with the operating
    /// system's error number. While it waits, the Follow waits as well on the
    /// breaking of the connection that holds the session's thread: where that
    /// connection breaks, Codex unloaded the thread, and the Follow ends with
    /// no outcome, `Unanswered`, which the Nexus reads as its harness gone
    /// down.
    fn emit(&self) -> Result<Following_Data, Unobserved> {
        let breaking = Connection::holding(&self.session_id.0);
        match rollout::follow(
            &self.transcripts.0,
            &self.session_id.0,
            self.offset,
            super::duration(&self.milliseconds),
            breaking.as_ref().map(|breaking| breaking.as_fd()),
        ) {
            Ok(rollout::Watched::Grown(followed)) => {
                Ok(Following_Data::Followed(Following_Data_Followed_Data {
                    event_vector: followed.events,
                    offset: followed.offset,
                }))
            }
            Ok(rollout::Watched::Quiet) => Ok(Following_Data::Quiet),
            Ok(rollout::Watched::Broken) => Err(Unobserved::Unanswered),
            Err(error) => Ok(Following_Data::Unfollowed(i64::from(
                error.raw_os_error().unwrap_or(0),
            ))),
        }
    }
}

/// Ethos Zero generates the carrier and its outcomes, not the dispatch.
impl Emittable for Emission {
    type Outcome = Outcome;

    fn emit(&self) -> Result<Outcome, Unobserved> {
        match self {
            Emission::ThreadStart(emission) => emission.emit().map(Outcome::Starting),
            Emission::ThreadUnload(emission) => emission.emit().map(Outcome::Stopping),
            Emission::ThreadResume(emission) => emission.emit().map(Outcome::Resuming),
            Emission::ThreadArchive(emission) => emission.emit().map(Outcome::Ending),
            Emission::LoadedList(emission) => emission.emit().map(Outcome::Listing),
            Emission::TurnStart(emission) => emission.emit().map(Outcome::Sending),
            Emission::TurnInterrupt(emission) => emission.emit().map(Outcome::Interrupting),
            Emission::RateLimitsRead(emission) => emission.emit().map(Outcome::Metering),
            Emission::ResetConsume(emission) => emission.emit().map(Outcome::Redeeming),
            Emission::Follow(emission) => emission.emit().map(Outcome::Following),
        }
    }
}
