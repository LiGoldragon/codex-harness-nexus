//! Each emission, made of the connection and the rollout, and turned into the
//! outcome the Nexus matches on. What Codex answered is read into a type of
//! this module's own, turned into the outcome, and dropped.

use super::connection::{Connection, Failure};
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
use serde::Deserialize;
use serde_json::{json, Value};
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
fn thread_settings(model: &Model, model_id: &str) -> serde_json::Map<String, Value> {
    let mut config = serde_json::Map::new();
    config.insert(
        CODEX_EFFORT_CONFIGURATION_KEY.to_owned(),
        json!(model.effort_word()),
    );
    let mut settings = serde_json::Map::new();
    settings.insert("model".to_owned(), json!(model_id));
    settings.insert("config".to_owned(), Value::Object(config));
    settings.insert("approvalPolicy".to_owned(), json!(NEVER_ASK));
    settings
}

/// The settings with what names the thread joined to them.
fn with(mut settings: serde_json::Map<String, Value>, key: &str, value: Value) -> Value {
    settings.insert(key.to_owned(), value);
    Value::Object(settings)
}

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
    outcome: String,
}

impl Consumed {
    /// What Codex's outcome is read as: a reset credit spent, now or by this
    /// attempt before, is Redeemed; none there, or none due, is
    /// Unredeemable, as Codex gives no code for it.
    fn redeeming(&self) -> Redeeming_Data {
        match self.outcome.as_str() {
            "reset" | "alreadyRedeemed" => Redeeming_Data::Redeemed,
            _ => Redeeming_Data::Unredeemable,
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
        "codex-harness-{}-{nanoseconds}-{}",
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
        let settings = thread_settings(&self.model, &self.model_id.0);
        ended(
            Connection::loading(
                &self.server,
                "thread/start",
                with(settings, "cwd", json!(self.directory.0)),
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
            Connection::letting_go(
                &self.server,
                "thread/unsubscribe",
                json!({ "threadId": self.session_id.0 }),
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
        let settings = thread_settings(&self.model, &self.model_id.0);
        ended(
            Connection::loading(
                &self.server,
                "thread/resume",
                with(settings, "threadId", json!(self.session_id.0)),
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
            Connection::letting_go(
                &self.server,
                "thread/archive",
                json!({ "threadId": self.session_id.0 }),
                &self.session_id.0,
            ),
            done(Ending_Data::Ended),
            Ending_Data::Unended,
        )
    }
}

impl LoadedList_Data {
    /// Every thread Codex lists loaded, page after page.
    fn loaded(&self) -> Result<Vec<SessionId>, Failure> {
        let mut loaded = Vec::new();
        let mut cursor: Option<String> = None;
        loop {
            let params = match &cursor {
                Some(cursor) => json!({ "cursor": cursor }),
                None => json!({}),
            };
            let page: LoadedThreads = serde_json::from_value(Connection::request(
                &self.server,
                "thread/loaded/list",
                params,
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
        let text = encode(&self.message);
        ended(
            Connection::request(
                &self.server,
                "turn/start",
                json!({
                    "threadId": self.session_id.0,
                    "input": [{ "type": "text", "text": text, "text_elements": [] }],
                }),
            ),
            done(Sending_Data::Sent),
            Sending_Data::Unsent,
        )
    }
}

impl TurnInterrupt_Data {
    /// The turn the thread is running, when it runs one.
    fn running(&self) -> Result<Option<String>, Failure> {
        let read: ReadThread = serde_json::from_value(Connection::request(
            &self.server,
            "thread/read",
            json!({ "threadId": self.session_id.0, "includeTurns": true }),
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
    /// interrupt asks for.
    fn emit(&self) -> Result<Interrupting_Data, Unobserved> {
        let running = match self.running() {
            Ok(running) => running,
            Err(Failure::Refused(code)) => return Ok(Interrupting_Data::Uninterrupted(code)),
            Err(Failure::Unobserved(unobserved)) => return Err(unobserved),
        };
        let Some(turn) = running else {
            return Ok(Interrupting_Data::Interrupted);
        };
        ended(
            Connection::request(
                &self.server,
                "turn/interrupt",
                json!({ "threadId": self.session_id.0, "turnId": turn }),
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
            Connection::request(&self.server, "account/rateLimits/read", Value::Null),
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
    /// code.
    fn emit(&self) -> Result<Redeeming_Data, Unobserved> {
        ended(
            Connection::request(
                &self.server,
                "account/rateLimitResetCredit/consume",
                json!({ "idempotencyKey": idempotency_key() }),
            ),
            |value| {
                serde_json::from_value::<Consumed>(value)
                    .ok()
                    .map(|consumed| consumed.redeeming())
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
