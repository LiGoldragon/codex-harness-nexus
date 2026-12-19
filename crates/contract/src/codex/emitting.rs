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
use crate::signal::{Minutes, Percent, Quota, Resets, ResetsAt, Window};
use capsule::signal::{Model, QuintupleEffort, SextupleEffort};
use harness::SessionId;
use nexus::Unobserved;
use serde::Deserialize;
use serde_json::{json, Value};
use shared_translator::encode;
use std::sync::atomic::{AtomicU64, Ordering};
use translator_contract::Emittable;

/// An effort, as the word Codex calls it by.
trait Worded {
    fn word(&self) -> &'static str;
}

impl Worded for QuintupleEffort {
    fn word(&self) -> &'static str {
        match self {
            QuintupleEffort::Low => "low",
            QuintupleEffort::Medium => "medium",
            QuintupleEffort::High => "high",
            QuintupleEffort::ExtraHigh => "xhigh",
            QuintupleEffort::Max => "max",
        }
    }
}

impl Worded for SextupleEffort {
    fn word(&self) -> &'static str {
        match self {
            SextupleEffort::Low => "low",
            SextupleEffort::Medium => "medium",
            SextupleEffort::High => "high",
            SextupleEffort::ExtraHigh => "xhigh",
            SextupleEffort::Max => "max",
            SextupleEffort::Ultra => "ultra",
        }
    }
}

/// The effort a model carries, as the word Codex takes it by.
fn effort_word(model: &Model) -> &'static str {
    match model {
        Model::Fable(effort)
        | Model::Opus(effort)
        | Model::Sonnet(effort)
        | Model::Haiku(effort)
        | Model::Luna(effort) => effort.word(),
        Model::Astra(effort) | Model::Sol(effort) | Model::Terra(effort) => effort.word(),
    }
}

/// What a thread is begun or brought up with: its model, and its effort as
/// the configuration Codex reads it from.
fn model_settings(model: &Model, model_id: &str) -> (Value, Value) {
    (
        json!(model_id),
        json!({ "model_reasoning_effort": effort_word(model) }),
    )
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
    rate_limit_reset_credits: Option<Credits>,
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
struct Credits {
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
            resets: Resets(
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
    /// Whether a reset credit was spent, now or by this attempt before.
    fn redeemed(&self) -> bool {
        matches!(self.outcome.as_str(), "reset" | "alreadyRedeemed")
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

/// What the answer of Codex to `thread/start` is read as.
fn started(value: Value) -> Option<Starting_Data> {
    serde_json::from_value::<StartedThread>(value)
        .ok()
        .map(|started| Starting_Data::Started(SessionId(started.thread.id)))
}

impl Emittable for ThreadStart_Data {
    type Outcome = <Self as Emitted>::Outcome;

    fn emit(&self) -> Result<Starting_Data, Unobserved> {
        let (model, config) = model_settings(&self.model, &self.model_id.0);
        ended(
            Connection::request(
                &self.server.0,
                "thread/start",
                json!({ "model": model, "cwd": self.directory.0, "config": config }),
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
            Connection::request(
                &self.server.0,
                "thread/unsubscribe",
                json!({ "threadId": self.session_id.0 }),
            ),
            done(Stopping_Data::Stopped),
            Stopping_Data::Unstopped,
        )
    }
}

impl Emittable for ThreadResume_Data {
    type Outcome = <Self as Emitted>::Outcome;

    fn emit(&self) -> Result<Resuming_Data, Unobserved> {
        let (model, config) = model_settings(&self.model, &self.model_id.0);
        ended(
            Connection::request(
                &self.server.0,
                "thread/resume",
                json!({ "threadId": self.session_id.0, "model": model, "config": config }),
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
            Connection::request(
                &self.server.0,
                "thread/archive",
                json!({ "threadId": self.session_id.0 }),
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
                &self.server.0,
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
                &self.server.0,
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
            &self.server.0,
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
                &self.server.0,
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
            Connection::request(&self.server.0, "account/rateLimits/read", Value::Null),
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
    /// there or none was due, has no error code of Codex's to carry: it is
    /// `Unredeemed.0`.
    fn emit(&self) -> Result<Redeeming_Data, Unobserved> {
        ended(
            Connection::request(
                &self.server.0,
                "account/rateLimitResetCredit/consume",
                json!({ "idempotencyKey": idempotency_key() }),
            ),
            |value| {
                serde_json::from_value::<Consumed>(value)
                    .ok()
                    .map(|consumed| {
                        if consumed.redeemed() {
                            Redeeming_Data::Redeemed
                        } else {
                            Redeeming_Data::Unredeemed(0)
                        }
                    })
            },
            Redeeming_Data::Unredeemed,
        )
    }
}

impl Emittable for Follow_Data {
    type Outcome = <Self as Emitted>::Outcome;

    /// The rollout's rows after the offset, as events. A rollout that cannot
    /// be read is `Unfollowed` with the operating system's error number.
    fn emit(&self) -> Result<Following_Data, Unobserved> {
        Ok(
            match rollout::follow(&self.transcripts.0, &self.session_id.0, self.offset) {
                Ok(followed) => Following_Data::Followed(Following_Data_Followed_Data {
                    event_vector: followed.events,
                    offset: followed.offset,
                }),
                Err(error) => {
                    Following_Data::Unfollowed(i64::from(error.raw_os_error().unwrap_or(0)))
                }
            },
        )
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
