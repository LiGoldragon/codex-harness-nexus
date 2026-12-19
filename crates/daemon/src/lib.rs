//! The Codex Harness Nexus: one Matrix behind a mutex, kept whole in a file,
//! the public and the meta signal answered over it, and every effect an
//! emission its translator carries out. The Nexus makes no string and works on
//! none: it matches on the variants of its contracts. The serving itself is
//! every Nexus's, in `nexus-serving`; how a session's state moves on each
//! event is every Harness Nexus's, in the harness library.
//!
//! A session whose harness is up has one Follow outstanding: a loop on a
//! thread of its own emits it, carrying the Follow time configured now,
//! applies the events it answers with, and emits it again while the
//! session's harness is up and the session is kept. Growth is answered at
//! once; a Follow whose time passes with no growth answers Quiet: nothing
//! changes, and the loop goes on or ends as the session stands, so the Follow
//! time bounds only how long a Follow outlasts a session let go. Each loop
//! has an epoch; a Stop, an End, a Resume or a List that finds the harness
//! gone makes the loop's epoch stale, and a Follow that answers late is
//! dropped unread, to be read again from the offset kept. A Follow that ends
//! with no outcome tells that the connection that held the session's thread
//! is gone, or that the translator is: the session's harness is down, and
//! that is kept and published at once. A Follow that ends Unfollowed ends its
//! loop, the harness still up, and the next List, Resume, HarnessReset or
//! Configure.Transcripts follows the session again.
//!
//! The inputs that act on one session's harness (Stop, Resume, HarnessReset,
//! End, Send, Interrupt), and a reset kept that comes due, are made in the
//! session's turn, one after another: a Stop or an End that crosses a reset
//! holds, and a Send goes to the harness brought up. A session is Working
//! from the Nexus's own Sent, so a reset kept waits out the turn it began.
//!
//! At its start, before any input is answered, the Nexus asks each socket a
//! session is kept on which sessions are loaded, as a List does: a session is
//! Up where Codex lists it loaded, Down where it does not; a socket that
//! cannot be reached loads nothing, so its sessions are Down, and one that
//! refuses or gives no answer in time leaves its sessions as they were. Then
//! each session's rows after the offset written are read again. Its
//! translator is started beside it, and may not listen yet: an emission no
//! translator took is emitted again, after the admission's retry delay,
//! until one takes it.
//!
//! The Matrix is kept whole in its file only for what cannot be read again:
//! a session kept or kept no more, its harness up or down, a reset kept or
//! done, a Configure. A row moves the Matrix in memory alone.
//!
//! A subscriber is told Subscribed once, then each Changed and Failed. One
//! that has not yet taken a change of a session is given that session's
//! newest change alone, in its place: no change queues, and no number bounds
//! what waits for it. Every Failed reaches it: a newer one replaces none.

use capsule::signal::{Directory, Model, ModelId};
use codex_harness::emission::{
    Emission, Ending_Data, Follow_Data, Following_Data, Following_Data_Followed_Data,
    Interrupting_Data, Listing_Data, LoadedList_Data, Metering_Data, Outcome, RateLimitsRead_Data,
    Redeeming_Data, ResetConsume_Data, Resuming_Data, Sending_Data, Starting_Data, Stopping_Data,
    ThreadArchive_Data, ThreadResume_Data, ThreadStart_Data, ThreadUnload_Data, TurnInterrupt_Data,
    TurnStart_Data,
};
use codex_harness::matrix::Kept;
use codex_harness::meta::Set;
use codex_harness::signal::{
    Adopt_Data, Failed_Data, Observed, Output, Presence, Quota, Send_Data, Server, Socket,
    Start_Data,
};
use codex_harness::FollowTime;
use codex_harness_nexus_wire::matrix_file::{Matrix, MatrixFile};
use codex_harness_nexus_wire::{CodexHarnessNexus, ValidAdmission};
use futures_util::stream::{self, StreamExt};
use harness::{Event, Offset, SessionId, State, Tokens, WorkId};
use nexus_serving::{
    EmissionLane, Emitting, MetaAnswering, PeerAdmitting, PublicServing, Rejection, Reply,
    SubscriptionClosing, TransportBounded, Unobserved,
};
use shared_translator::Caller;
use signal::{Following, Frame, FrameCapacity};
use std::collections::{HashMap, VecDeque};
use std::convert::Infallible;
use std::pin::Pin;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, Weak};
use std::time::Duration;

/// The Codex Harness Nexus's four socket paths in its place.
pub type SocketPaths = nexus_serving::SocketPaths<CodexHarnessNexus>;

/// One accepted public connection.
pub type AcceptedPublic = nexus_serving::AcceptedPublic<()>;

/// One public connection, served with the Nexus's bodies.
pub type PublicConnection = nexus_serving::PublicConnection<Codex<TranslatorLane>>;

/// One meta connection, served with the Nexus's bodies.
pub type MetaConnection = nexus_serving::MetaConnection<Codex<TranslatorLane>>;

/// The bounds the public socket is served within: the admission the pair
/// launcher handed the Nexus.
pub struct Bounds {
    pub admission: ValidAdmission,
}

impl TransportBounded for Bounds {
    fn transport_timeout(&self) -> Duration {
        self.admission.deadline
    }

    fn frame_capacity(&self) -> FrameCapacity {
        FrameCapacity::from(self.admission.frame_capacity)
    }
}

/// What carries an emission to its translator and brings its outcome back,
/// or says that it could not.
pub trait Emitter: Send + Sync + 'static {
    fn emit(&self, emission: Emission) -> Result<Outcome, Unobserved>;
}

/// The lane to the paired translator's public socket, within the admission.
pub struct TranslatorLane {
    lane: EmissionLane,
    admission: ValidAdmission,
}

impl TranslatorLane {
    pub fn new(paths: &SocketPaths, admission: ValidAdmission) -> Self {
        Self {
            lane: EmissionLane::from(paths.translator.clone()),
            admission,
        }
    }
}

impl Emitter for TranslatorLane {
    fn emit(&self, emission: Emission) -> Result<Outcome, Unobserved> {
        self.lane.emit::<_, Outcome>(
            &emission,
            self.admission.deadline,
            self.admission.frame_capacity,
        )
    }
}

/// What a subscriber is told after it subscribed: a session that changed, or
/// a session and the error its harness exposed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Told {
    Changed(Observed),
    Failed(Failed_Data),
}

/// Every session kept, as a subscriber holds them: the state a subscription
/// opens on, which each change to one session folds into.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ObservedSessions(pub Vec<Observed>);

impl Following for ObservedSessions {
    type Change = Told;

    /// The change replaces the session it is of, or joins it; a session that
    /// ended leaves. A failure changes no session: its state moves by the
    /// Changed told beside it.
    fn after(state: Self, change: Told) -> Self {
        let Told::Changed(change) = change else {
            return state;
        };
        let mut sessions = state.0;
        let held = sessions
            .iter()
            .position(|observed| observed.session_id == change.session_id);
        match (held, change.state == State::Ended) {
            (Some(index), true) => {
                sessions.remove(index);
            }
            (Some(index), false) => sessions[index] = change,
            (None, true) => {}
            (None, false) => sessions.push(change),
        }
        Self(sessions)
    }
}

/// What waits for one subscriber, in the order it came: each failure told,
/// every one, and for each session whose change it has not taken, that
/// session's newest change alone, in the turn its first came.
#[derive(Default)]
struct Waiting {
    order: VecDeque<Queued>,
    newest: HashMap<SessionId, Observed>,
}

/// One turn of what waits: a session's newest change, held in `newest`, or
/// a failure, held whole.
enum Queued {
    Changed(SessionId),
    Failed(Failed_Data),
}

impl Waiting {
    /// What is told: a change in place of the one of its session that was
    /// waiting, which keeps its turn; a failure after everything waiting,
    /// replacing none.
    fn put(&mut self, told: Told) {
        match told {
            Told::Changed(observed) => {
                let session = observed.session_id.clone();
                if self.newest.insert(session.clone(), observed).is_none() {
                    self.order.push_back(Queued::Changed(session));
                }
            }
            Told::Failed(failed) => self.order.push_back(Queued::Failed(failed)),
        }
    }

    fn take(&mut self) -> Option<Told> {
        loop {
            match self.order.pop_front()? {
                Queued::Changed(session) => {
                    if let Some(observed) = self.newest.remove(&session) {
                        return Some(Told::Changed(observed));
                    }
                }
                Queued::Failed(failed) => return Some(Told::Failed(failed)),
            }
        }
    }
}

/// One subscriber's: what waits for it, and what wakes its stream.
#[derive(Default)]
struct Mailbox {
    waiting: Mutex<Waiting>,
    woken: tokio::sync::Notify,
}

impl Mailbox {
    fn put(&self, told: Told) {
        locked(&self.waiting).put(told);
        self.woken.notify_one();
    }

    fn take(&self) -> Option<Told> {
        locked(&self.waiting).take()
    }

    /// The next told, waited for.
    async fn next(self: Arc<Self>) -> Option<(Frame<ObservedSessions, Told>, Arc<Self>)> {
        loop {
            if let Some(told) = self.take() {
                return Some((Frame::Changed(told), self));
            }
            self.woken.notified().await;
        }
    }
}

/// Every subscriber, each as long as its stream is open.
#[derive(Default)]
struct Subscribers {
    open: Mutex<Vec<Weak<Mailbox>>>,
}

impl Subscribers {
    /// Told to every subscriber whose stream is open; one whose stream is
    /// gone is forgotten.
    fn tell(&self, told: Told) {
        let mut open = locked(&self.open);
        open.retain(|mailbox| match mailbox.upgrade() {
            Some(mailbox) => {
                mailbox.put(told.clone());
                true
            }
            None => false,
        });
    }

    /// A stream that opens on the sessions given, Subscribed, then carries
    /// what is told from now. It is opened under the Matrix's lock, which
    /// every telling is made under, so it misses nothing after them.
    fn open(&self, sessions: Vec<Observed>) -> signal::Stream<ObservedSessions, Told> {
        let mailbox = Arc::new(Mailbox::default());
        locked(&self.open).push(Arc::downgrade(&mailbox));
        let opened = stream::iter([Frame::Opened(ObservedSessions(sessions))]);
        let following = stream::unfold(mailbox, Mailbox::next);
        let frames: Pin<
            Box<dyn futures_util::Stream<Item = Frame<ObservedSessions, Told>> + Send>,
        > = Box::pin(opened.chain(following));
        signal::Stream::from(frames)
    }
}

fn locked<Held>(mutex: &Mutex<Held>) -> MutexGuard<'_, Held> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Each session's turn: the inputs that act on one session's harness, and a
/// reset kept that comes due, take it, one after another, so none crosses
/// another. A turn is taken before the Matrix's lock, and never while that
/// lock is held.
#[derive(Default)]
struct Turns {
    held: Mutex<HashMap<SessionId, Arc<Mutex<()>>>>,
}

impl Turns {
    fn of(&self, session: &SessionId) -> Arc<Mutex<()>> {
        Arc::clone(locked(&self.held).entry(session.clone()).or_default())
    }

    /// The turn of a session kept no more is forgotten: whoever waits on it
    /// finds the session unknown.
    fn forget(&self, session: &SessionId) {
        locked(&self.held).remove(session);
    }
}

/// What a socket's list tells of the sessions kept on it.
enum SocketListing {
    /// The sessions loaded there: each kept on it is Up where it is listed,
    /// Down where it is not. A socket that cannot be reached loads nothing.
    Loaded(Vec<SessionId>),
    /// It refused, or gave no answer: its sessions are as they were.
    Untold,
}

/// What the Nexus holds, what its file holds, and what it keeps of the
/// loops that follow.
struct Working {
    matrix: Matrix,
    /// The Matrix as its file was last written with it.
    written: Matrix,
    /// The epoch of the loop that follows each session now.
    loops: HashMap<SessionId, u64>,
    last_epoch: u64,
}

impl Working {
    fn kept(&self, session: &SessionId) -> Option<&Kept> {
        self.matrix
            .sessions
            .0
            .iter()
            .find(|kept| &kept.observed.session_id == session)
    }

    fn kept_mut(&mut self, session: &SessionId) -> Option<&mut Kept> {
        self.matrix
            .sessions
            .0
            .iter_mut()
            .find(|kept| &kept.observed.session_id == session)
    }

    /// A new epoch for the session's loop, which makes every older one stale.
    fn next_epoch(&mut self, session: &SessionId) -> u64 {
        self.last_epoch += 1;
        self.loops.insert(session.clone(), self.last_epoch);
        self.last_epoch
    }

    fn current(&self, session: &SessionId, epoch: u64) -> bool {
        self.loops.get(session) == Some(&epoch)
    }

    /// The Server a call on a socket is made to: that socket, and the time
    /// configured now.
    fn server(&self, socket: &Socket) -> Server {
        Server {
            socket: socket.clone(),
            milliseconds: self.matrix.configuration.server.milliseconds,
        }
    }

    /// The id a Model is started with, by the Capsule's lookup on the
    /// Latests: none where its variant has no Latest.
    fn model_id(&self, model: &Model) -> Option<ModelId> {
        self.matrix
            .configuration
            .latests
            .model_id_of_model_variant(model)
            .cloned()
    }

    /// A session's Server, Model and the id its Model is started with, if its
    /// Model has a Latest: what an emission for it carries; `Unknown` where
    /// the session is not kept.
    fn placed(&self, session: &SessionId) -> Result<Placed, Output> {
        let kept = self.kept(session).ok_or(Output::Unknown)?;
        Ok(Placed {
            server: self.server(&kept.socket),
            model: kept.observed.model.clone(),
            model_id: self.model_id(&kept.observed.model),
            state: kept.observed.state.clone(),
            presence: kept.observed.presence.clone(),
        })
    }
}

struct Held<Carrying> {
    working: Mutex<Working>,
    turns: Turns,
    subscribers: Subscribers,
    emitter: Carrying,
    matrix_file: MatrixFile,
    bounds: Arc<Bounds>,
}

/// The Codex Harness Nexus, shared by the accepting threads, every connection
/// and the loops that follow.
pub struct Codex<Carrying> {
    held: Arc<Held<Carrying>>,
}

impl<Carrying> Clone for Codex<Carrying> {
    fn clone(&self) -> Self {
        Self {
            held: Arc::clone(&self.held),
        }
    }
}

/// The outcome an emission was answered with, as the one its kind carries.
trait Outcomed: Sized {
    fn outcomed(outcome: Outcome) -> Option<Self>;
}

macro_rules! outcomed {
    ($($data:ident => $variant:ident),* $(,)?) => {$(
        impl Outcomed for $data {
            fn outcomed(outcome: Outcome) -> Option<Self> {
                match outcome {
                    Outcome::$variant(outcomed) => Some(outcomed),
                    _ => None,
                }
            }
        }
    )*};
}

outcomed! {
    Starting_Data => Starting,
    Stopping_Data => Stopping,
    Resuming_Data => Resuming,
    Ending_Data => Ending,
    Listing_Data => Listing,
    Sending_Data => Sending,
    Interrupting_Data => Interrupting,
    Metering_Data => Metering,
    Redeeming_Data => Redeeming,
    Following_Data => Following,
}

/// What a loop does after it has applied what a Follow answered.
enum Next {
    Again,
    Done,
}

impl<Carrying: Emitter> Codex<Carrying> {
    pub fn new(
        matrix: Matrix,
        matrix_file: MatrixFile,
        emitter: Carrying,
        admission: ValidAdmission,
    ) -> Self {
        Self {
            held: Arc::new(Held {
                working: Mutex::new(Working {
                    written: matrix.clone(),
                    matrix,
                    loops: HashMap::new(),
                    last_epoch: 0,
                }),
                turns: Turns::default(),
                subscribers: Subscribers::default(),
                emitter,
                matrix_file,
                bounds: Arc::new(Bounds { admission }),
            }),
        }
    }

    /// The Nexus's start, before any input is answered: `LoadedList` to each
    /// socket a session is kept on, as a List asks it, each session that is
    /// Up then followed from the offset written. Then each session's rows
    /// after the offset written are read again, so it comes to the state it
    /// had: one Down is followed once, as an adopted one is, its rows read
    /// and then rested. The translator is started beside the Nexus and may
    /// not listen yet, so each `LoadedList` is emitted until a translator
    /// takes it.
    pub fn begin(&self) {
        let loaded = self
            .servers_kept()
            .into_iter()
            .map(|server| {
                let listed = self.reached(Emission::LoadedList(LoadedList_Data {
                    server: server.clone(),
                }));
                Self::loaded(server, listed)
            })
            .collect();
        self.listed(loaded);
        let mut working = self.working();
        let unfollowed: Vec<SessionId> = working
            .matrix
            .sessions
            .0
            .iter()
            .map(|kept| kept.observed.session_id.clone())
            .filter(|session| !working.loops.contains_key(session))
            .collect();
        for session in unfollowed {
            self.follow(&mut working, &session);
        }
    }

    /// The bounds its public socket is served within.
    pub fn bounds(&self) -> Arc<Bounds> {
        Arc::clone(&self.held.bounds)
    }

    fn working(&self) -> MutexGuard<'_, Working> {
        locked(&self.held.working)
    }

    fn every(working: &Working) -> Vec<Observed> {
        working
            .matrix
            .sessions
            .0
            .iter()
            .map(|kept| kept.observed.clone())
            .collect()
    }

    /// The Matrix kept whole where it lives, beside and then renamed, where it
    /// tells what cannot be read again: a session kept or kept no more, its
    /// harness up or down, a reset kept or done. A row writes no file; the
    /// rows are written with the next such change. A Matrix that cannot be
    /// written is reported, and the Nexus goes on with it as it is held.
    fn keep(&self, working: &mut Working) {
        if !working.matrix.changed_beyond_rows(&working.written) {
            return;
        }
        match self.held.matrix_file.write(&working.matrix) {
            Ok(()) => working.written = working.matrix.clone(),
            Err(error) => eprintln!("Codex Harness Nexus could not keep its Matrix: {error}"),
        }
    }

    /// Told to every subscriber; made under the Matrix's lock.
    fn publish(&self, told: Told) {
        self.held.subscribers.tell(told);
    }

    /// One emission's outcome, as its own kind, or the output that tells it
    /// was not observed.
    fn emitted<Kind: Outcomed>(&self, emission: Emission) -> Result<Kind, Output> {
        Self::outcome(self.held.emitter.emit(emission))
    }

    /// One emission's outcome, as `emitted` tells it, the emission made
    /// again, after the admission's retry delay, while no translator takes
    /// it (`Unsubmitted`): nothing was done, so it is made again unchanged.
    /// The Nexus's start alone emits so, as its translator is started beside
    /// it; a translator that never comes up ends the pair, and the Nexus
    /// with it.
    fn reached<Kind: Outcomed>(&self, emission: Emission) -> Result<Kind, Output> {
        loop {
            match self.held.emitter.emit(emission.clone()) {
                Err(Unobserved::Unsubmitted) => {
                    std::thread::sleep(self.held.bounds.admission.retry_delay)
                }
                emitted => return Self::outcome(emitted),
            }
        }
    }

    fn outcome<Kind: Outcomed>(emitted: Result<Outcome, Unobserved>) -> Result<Kind, Output> {
        match emitted {
            Ok(outcome) => {
                Kind::outcomed(outcome).ok_or(Output::Unobserved(Unobserved::Unanswered))
            }
            Err(unobserved) => Err(Output::Unobserved(unobserved)),
        }
    }

    /// The Server of each socket a session is kept on, each once, within the
    /// time configured now.
    fn servers_kept(&self) -> Vec<Server> {
        let working = self.working();
        let mut sockets: Vec<Socket> = Vec::new();
        for kept in &working.matrix.sessions.0 {
            if !sockets.contains(&kept.socket) {
                sockets.push(kept.socket.clone());
            }
        }
        sockets
            .iter()
            .map(|socket| working.server(socket))
            .collect()
    }

    /// What a socket's list tells: the sessions loaded there; nothing loaded
    /// where the socket cannot be reached (`Unadmitted`: the translator could
    /// not open it, within the time), reported; nothing told where it
    /// refused, gave no answer in time, or the emission went otherwise
    /// unobserved, reported, and its sessions are as they were.
    fn loaded(server: Server, listed: Result<Listing_Data, Output>) -> (Socket, SocketListing) {
        let listing = match listed {
            Ok(Listing_Data::Loaded(sessions)) => SocketListing::Loaded(sessions),
            Err(Output::Unobserved(Unobserved::Rejected(Rejection::Unadmitted))) => {
                eprintln!(
                    "Codex Harness Nexus cannot reach {}: nothing is loaded there",
                    server.socket.0
                );
                SocketListing::Loaded(Vec::new())
            }
            untold => {
                eprintln!(
                    "Codex Harness Nexus is told nothing loaded on {}, and its sessions are as they were: {untold:?}",
                    server.socket.0
                );
                SocketListing::Untold
            }
        };
        (server.socket, listing)
    }

    /// Each session made Up where its socket lists it loaded, Down where it
    /// does not, and as it was where its socket told nothing, with what
    /// follows from it: one Up and not followed is followed again. A session
    /// on a socket that was not asked is left as it is. The Matrix is kept,
    /// and every session told as it is now.
    fn listed(&self, loaded: Vec<(Socket, SocketListing)>) -> Vec<Observed> {
        let mut working = self.working();
        let held: Vec<(SessionId, Socket)> = working
            .matrix
            .sessions
            .0
            .iter()
            .map(|kept| (kept.observed.session_id.clone(), kept.socket.clone()))
            .collect();
        for (session, socket) in held {
            let Some((_, listing)) = loaded.iter().find(|(listed, _)| *listed == socket) else {
                continue;
            };
            let presence = match listing {
                SocketListing::Loaded(sessions) if sessions.contains(&session) => Presence::Up,
                SocketListing::Loaded(_) => Presence::Down,
                SocketListing::Untold => match working.kept(&session) {
                    Some(kept) => kept.observed.presence.clone(),
                    None => continue,
                },
            };
            self.presented(&mut working, &session, presence);
        }
        self.keep(&mut working);
        Self::every(&working)
    }

    /// Each session's presence made again what it is, with what follows from
    /// it: one Up whose Follow ended on its own is followed again.
    fn presented_again(&self, working: &mut Working) {
        let held: Vec<(SessionId, Presence)> = working
            .matrix
            .sessions
            .0
            .iter()
            .map(|kept| {
                (
                    kept.observed.session_id.clone(),
                    kept.observed.presence.clone(),
                )
            })
            .collect();
        for (session, presence) in held {
            self.presented(working, &session, presence);
        }
    }

    /// The session's own turn taken, then `act` done in it: the inputs that
    /// act on one session's harness, and a reset kept that comes due, are
    /// made one after another.
    fn in_turn<Done>(&self, session: &SessionId, act: impl FnOnce() -> Done) -> Done {
        let turn = self.held.turns.of(session);
        let _held = locked(&turn);
        act()
    }

    /// A Follow outstanding for the session, on a thread of its own, in place
    /// of any that is.
    fn follow(&self, working: &mut Working, session: &SessionId) {
        let epoch = working.next_epoch(session);
        let codex = self.clone();
        let session = session.clone();
        std::thread::spawn(move || codex.following(session, epoch));
    }

    /// Its Follow is outstanding no more: a Follow that answers late is
    /// dropped.
    fn unfollow(working: &mut Working, session: &SessionId) {
        working.loops.remove(session);
    }

    /// The session's Follow, emitted again and again, each with the Follow
    /// time configured now, while its epoch is the current one, the session
    /// is kept and its harness is up.
    fn following(self, session: SessionId, epoch: u64) {
        loop {
            let follow = {
                let working = self.working();
                let Some(kept) = working.kept(&session) else {
                    return;
                };
                if !working.current(&session, epoch) {
                    return;
                }
                Follow_Data {
                    transcripts: working.matrix.configuration.transcripts.clone(),
                    session_id: session.clone(),
                    offset: kept.offset,
                    milliseconds: working.matrix.configuration.milliseconds,
                }
            };
            let next = match self.emitted::<Following_Data>(Emission::Follow(follow)) {
                Ok(Following_Data::Followed(followed)) => self.followed(&session, epoch, followed),
                Ok(Following_Data::Quiet) => self.quiet(&session, epoch),
                ended => {
                    self.unfollowed(&session, epoch, ended);
                    Next::Done
                }
            };
            match next {
                Next::Again => {}
                Next::Done => return,
            }
        }
    }

    /// A Follow whose time passed with no growth: nothing changes, and no
    /// offset is kept. Its loop goes on while its epoch is current and the
    /// session's harness is up; otherwise it ends.
    fn quiet(&self, session: &SessionId, epoch: u64) -> Next {
        let mut working = self.working();
        if !working.current(session, epoch) {
            return Next::Done;
        }
        let up = working
            .kept(session)
            .is_some_and(|kept| kept.observed.presence == Presence::Up);
        if up {
            Next::Again
        } else {
            Self::unfollow(&mut working, session);
            Next::Done
        }
    }

    /// A Follow of the current loop that ended without events. One that
    /// ended with no outcome, in whatever way, tells that the connection that
    /// held the session's thread is gone, or that the translator is: the
    /// session's harness is down, kept and published at once, until a List
    /// finds it loaded. One that ended `Unfollowed` is reported, its harness
    /// still up, and the next List, Resume, HarnessReset or
    /// Configure.Transcripts follows it again.
    fn unfollowed(&self, session: &SessionId, epoch: u64, ended: Result<Following_Data, Output>) {
        let mut working = self.working();
        if !working.current(session, epoch) {
            return;
        }
        Self::unfollow(&mut working, session);
        match ended {
            Err(Output::Unobserved(_)) => {
                self.presented(&mut working, session, Presence::Down);
                self.keep(&mut working);
            }
            ended => eprintln!(
                "Codex Harness Nexus follows {} no more: {ended:?}",
                session.0
            ),
        }
    }

    /// What a Follow answered, applied to the session, taken whole: each
    /// event moves its state and its tokens, and each change is published, a
    /// failure beside it. A row writes no file. A session whose harness is
    /// down has rested. A reset kept for the session is due where the state
    /// after the last event is Rested: it is done in the session's turn.
    fn followed(
        &self,
        session: &SessionId,
        epoch: u64,
        followed: Following_Data_Followed_Data,
    ) -> Next {
        let mut working = self.working();
        if !working.current(session, epoch) {
            return Next::Done;
        }
        let Some(kept) = working.kept_mut(session) else {
            return Next::Done;
        };
        let mut told = Vec::new();
        for event in &followed.event_vector {
            let before = kept.observed.clone();
            kept.observed.state = kept.observed.state.after(event, &mut kept.work_id_vector);
            if let Event::ContextSize(tokens) = event {
                kept.observed.tokens = *tokens;
            }
            if kept.observed != before {
                told.push(Told::Changed(kept.observed.clone()));
            }
            if let Event::Failed(failure) = event {
                told.push(Told::Failed(Failed_Data {
                    session_id: session.clone(),
                    failure: failure.clone(),
                }));
            }
        }
        kept.offset = followed.offset;
        if kept.observed.presence == Presence::Down {
            let before = kept.observed.clone();
            kept.observed.state = kept.observed.state.down(&mut kept.work_id_vector);
            if kept.observed != before {
                told.push(Told::Changed(kept.observed.clone()));
            }
        }
        let up = kept.observed.presence == Presence::Up;
        let resettable = kept.observed.state.resettable();
        let due = up && resettable && working.matrix.resets.0.contains(session);
        if !up {
            Self::unfollow(&mut working, session);
        }
        self.keep(&mut working);
        for told in told {
            self.publish(told);
        }
        drop(working);
        if due {
            self.due(session);
        }
        if up {
            Next::Again
        } else {
            Next::Done
        }
    }

    /// A reset kept, come due: done in the session's turn, where it is still
    /// kept for the session, its harness is up and it rests. A Stop or an
    /// End that came first holds, and a turn a Send began meanwhile keeps it
    /// waiting for the next Rested. A reset due whose model has no Latest
    /// cannot be done: it leaves `Resets`, which is kept, and it is reported
    /// on standard error. No Changed tells it, as nothing of the session
    /// changed: a Changed is published only for what is new, and the Notion
    /// has no other output that tells a dropped reset.
    fn due(&self, session: &SessionId) {
        let done = self.in_turn(session, || {
            let (server, model, model_id) = {
                let mut working = self.working();
                let Some(index) = working
                    .matrix
                    .resets
                    .0
                    .iter()
                    .position(|waiting| waiting == session)
                else {
                    return Ok(());
                };
                let placed = working.placed(session)?;
                if placed.presence == Presence::Down || !placed.state.resettable() {
                    return Ok(());
                }
                working.matrix.resets.0.remove(index);
                self.keep(&mut working);
                let Ok(model_id) = placed.launchable() else {
                    eprintln!(
                        "Codex Harness Nexus drops the reset kept for {}: {:?}, its model has no Latest",
                        session.0,
                        Output::Unlaunchable
                    );
                    return Ok(());
                };
                (placed.server, placed.model, model_id)
            };
            self.reset(server, session.clone(), model, model_id)
        });
        if let Err(output) = done {
            eprintln!(
                "Codex Harness Nexus could not reset the harness of {}: {output:?}",
                session.0
            );
        }
    }

    /// The harness of a session taken down and brought up again on the same
    /// session, its tools loaded anew, in the session's turn. A harness taken
    /// down and not brought up again is down: the session is Down, kept and
    /// published by its Changed, and the reset answers how the resume
    /// failed.
    fn reset(
        &self,
        server: Server,
        session: SessionId,
        model: Model,
        model_id: ModelId,
    ) -> Result<(), Output> {
        match self.emitted(Emission::ThreadUnload(ThreadUnload_Data {
            server: server.clone(),
            session_id: session.clone(),
        }))? {
            Stopping_Data::Stopped => {}
            Stopping_Data::Unstopped(code) => return Err(Output::Refused(code)),
        }
        let unresumed = match self.emitted(Emission::ThreadResume(ThreadResume_Data {
            server,
            session_id: session.clone(),
            model,
            model_id,
        })) {
            Ok(Resuming_Data::Resumed) => return Ok(()),
            Ok(Resuming_Data::Unresumed(code)) => Output::Refused(code),
            Err(unobserved) => unobserved,
        };
        let mut working = self.working();
        self.presented(&mut working, &session, Presence::Down);
        self.keep(&mut working);
        Err(unresumed)
    }

    /// A session's Server, Model and the id its Model is started with, if its
    /// Model has a Latest: what an emission for it carries; `Unknown` where
    /// the session is not kept.
    fn placed(&self, session: &SessionId) -> Result<Placed, Output> {
        self.working().placed(session)
    }

    /// The session's presence made what it is, with what follows from it: a
    /// harness that went down has rested its session and is followed no more;
    /// one that is up is followed.
    fn presented(&self, working: &mut Working, session: &SessionId, presence: Presence) {
        let Some(kept) = working.kept_mut(session) else {
            return;
        };
        let before = kept.observed.clone();
        if before.presence == Presence::Up && presence == Presence::Down {
            kept.observed.state = kept.observed.state.down(&mut kept.work_id_vector);
        }
        kept.observed.presence = presence.clone();
        let after = kept.observed.clone();
        match (before.presence.clone(), presence) {
            (Presence::Up, Presence::Down) => Self::unfollow(working, session),
            (_, Presence::Up) => {
                if !working.loops.contains_key(session) {
                    self.follow(working, session);
                }
            }
            (Presence::Down, Presence::Down) => {}
        }
        if after != before {
            self.publish(Told::Changed(after));
        }
    }
}

/// Where a session is, and on what.
struct Placed {
    server: Server,
    model: Model,
    /// The Latest of the Model's variant; none, and the session is not
    /// launched again, `Unlaunchable`.
    model_id: Option<ModelId>,
    state: State,
    presence: Presence,
}

impl Placed {
    /// The id the session's Model is launched with, or `Unlaunchable`,
    /// before any emission is made.
    fn launchable(&self) -> Result<ModelId, Output> {
        self.model_id.clone().ok_or(Output::Unlaunchable)
    }
}

/// The public signal: each input is its emissions, in order, and the first
/// refusal is its answer.
impl<Carrying: Emitter> codex_harness::signal::Answering for Codex<Carrying> {
    fn start(&self, start: &Start_Data) -> Result<SessionId, Output> {
        let (server, model_id) = {
            let working = self.working();
            let model_id = working.model_id(&start.model).ok_or(Output::Unlaunchable)?;
            (working.matrix.configuration.server.clone(), model_id)
        };
        let session = match self.emitted(Emission::ThreadStart(ThreadStart_Data {
            server: server.clone(),
            directory: start.directory.clone(),
            model: start.model.clone(),
            model_id,
        }))? {
            Starting_Data::Started(session) => session,
            Starting_Data::Unstarted(code) => return Err(Output::Refused(code)),
        };
        let mut working = self.working();
        let observed = Observed {
            session_id: session.clone(),
            thread_name: start.thread_name.clone(),
            model: start.model.clone(),
            state: State::Dry,
            tokens: Tokens(0),
            presence: Presence::Up,
        };
        self.joined(
            &mut working,
            observed,
            server.socket,
            start.directory.clone(),
        );
        Ok(session)
    }

    fn adopt(&self, adopt: &Adopt_Data) -> Result<(), Output> {
        let mut working = self.working();
        let socket = working.matrix.configuration.server.socket.clone();
        let observed = Observed {
            session_id: adopt.session_id.clone(),
            thread_name: adopt.thread_name.clone(),
            model: adopt.model.clone(),
            state: State::Dry,
            tokens: Tokens(0),
            presence: Presence::Down,
        };
        self.joined(&mut working, observed, socket, adopt.directory.clone());
        Ok(())
    }

    /// In the session's turn: a Stop that crosses a reset holds, the session
    /// Down once both are done.
    fn stop(&self, session: &SessionId) -> Result<(), Output> {
        self.in_turn(session, || {
            let placed = self.placed(session)?;
            match self.emitted(Emission::ThreadUnload(ThreadUnload_Data {
                server: placed.server,
                session_id: session.clone(),
            }))? {
                Stopping_Data::Stopped => {}
                Stopping_Data::Unstopped(code) => return Err(Output::Refused(code)),
            }
            let mut working = self.working();
            working.matrix.resets.0.retain(|waiting| waiting != session);
            self.presented(&mut working, session, Presence::Down);
            self.keep(&mut working);
            Ok(())
        })
    }

    fn resume(&self, session: &SessionId) -> Result<(), Output> {
        self.in_turn(session, || {
            let placed = self.placed(session)?;
            let model_id = placed.launchable()?;
            match self.emitted(Emission::ThreadResume(ThreadResume_Data {
                server: placed.server,
                session_id: session.clone(),
                model: placed.model,
                model_id,
            }))? {
                Resuming_Data::Resumed => {}
                Resuming_Data::Unresumed(code) => return Err(Output::Refused(code)),
            }
            let mut working = self.working();
            // Its harness is up on a connection of its own: its Follow is
            // emitted anew.
            Self::unfollow(&mut working, session);
            self.presented(&mut working, session, Presence::Up);
            self.keep(&mut working);
            Ok(())
        })
    }

    /// What the session's state calls for, decided in the session's turn
    /// under one hold of the Matrix. A session whose harness is down is
    /// answered `Reset` at once: nothing is done, and no Latest is looked up.
    /// One that is up and whose model has a Latest is followed again where
    /// its Follow ended on its own, then reset at once where it is Rested or
    /// Dry, or kept in `Resets` for its next Rested, so no Follow that lands
    /// between can leave it waiting a turn more. `Reset` answers when the
    /// reset is done or kept; a reset at once whose harness cannot be
    /// brought up again answers `Refused` with the code it gave, the session
    /// Down.
    fn harness_reset(&self, session: &SessionId) -> Result<(), Output> {
        self.in_turn(session, || {
            let (placed, model_id) = {
                let mut working = self.working();
                let placed = working.placed(session)?;
                if placed.presence == Presence::Down {
                    return Ok(());
                }
                let model_id = placed.launchable()?;
                self.presented(&mut working, session, Presence::Up);
                if !placed.state.resettable() {
                    if !working.matrix.resets.0.contains(session) {
                        working.matrix.resets.0.push(session.clone());
                    }
                    self.keep(&mut working);
                    return Ok(());
                }
                working.matrix.resets.0.retain(|waiting| waiting != session);
                self.keep(&mut working);
                (placed, model_id)
            };
            self.reset(placed.server, session.clone(), placed.model, model_id)
        })
    }

    /// In the session's turn: an End that crosses a reset holds, the session
    /// kept no more once both are done.
    fn end(&self, session: &SessionId) -> Result<(), Output> {
        self.in_turn(session, || self.ended(session))
    }

    /// Each session is Up where Codex lists it loaded on its socket, Down
    /// where it does not. A socket that cannot be reached loads nothing: its
    /// sessions are Down. One that refuses, or gives no answer in time,
    /// leaves its sessions as they were. Every session kept is answered, and
    /// one Up whose Follow ended on its own is followed again.
    fn list(&self) -> Result<Vec<Observed>, Output> {
        let loaded = self
            .servers_kept()
            .into_iter()
            .map(|server| {
                let listed = self.emitted(Emission::LoadedList(LoadedList_Data {
                    server: server.clone(),
                }));
                Self::loaded(server, listed)
            })
            .collect();
        Ok(self.listed(loaded))
    }

    /// A subscription is answered with a stream, which the public serving
    /// opens; asked for once, it is every session as it is now.
    fn subscribe(&self) -> Result<Vec<Observed>, Output> {
        Ok(Self::every(&self.working()))
    }

    /// In the session's turn, so a Send that crosses a reset goes to the
    /// harness brought up, and no turn is begun on the one going down. A
    /// turn the Nexus began is told at once: the session is Working from
    /// `Sent`, before its rollout tells it.
    fn send(&self, send: &Send_Data) -> Result<(), Output> {
        self.in_turn(&send.session_id, || {
            let placed = self.placed(&send.session_id)?;
            if placed.presence == Presence::Down {
                return Err(Output::Down);
            }
            match self.emitted(Emission::TurnStart(TurnStart_Data {
                server: placed.server,
                session_id: send.session_id.clone(),
                message: send.message.clone(),
            }))? {
                Sending_Data::Sent => {
                    self.sent(&send.session_id);
                    Ok(())
                }
                Sending_Data::Unsent(code) => Err(Output::Refused(code)),
            }
        })
    }

    fn interrupt(&self, session: &SessionId) -> Result<(), Output> {
        self.in_turn(session, || {
            let placed = self.placed(session)?;
            if placed.presence == Presence::Down {
                return Err(Output::Down);
            }
            match self.emitted(Emission::TurnInterrupt(TurnInterrupt_Data {
                server: placed.server,
                session_id: session.clone(),
            }))? {
                Interrupting_Data::Interrupted => Ok(()),
                Interrupting_Data::Uninterrupted(code) => Err(Output::Refused(code)),
            }
        })
    }

    fn meter(&self) -> Result<Quota, Output> {
        let server = self.working().matrix.configuration.server.clone();
        match self.emitted(Emission::RateLimitsRead(RateLimitsRead_Data { server }))? {
            Metering_Data::Metered(quota) => Ok(quota),
            Metering_Data::Unmetered(code) => Err(Output::Refused(code)),
        }
    }

    fn redeem(&self) -> Result<(), Output> {
        let server = self.working().matrix.configuration.server.clone();
        match self.emitted(Emission::ResetConsume(ResetConsume_Data { server }))? {
            Redeeming_Data::Redeemed => Ok(()),
            Redeeming_Data::Unredeemable => Err(Output::Unredeemable),
            Redeeming_Data::Unredeemed(code) => Err(Output::Refused(code)),
        }
    }
}

impl<Carrying: Emitter> Codex<Carrying> {
    /// The End's emission and what follows from it, in the session's turn.
    fn ended(&self, session: &SessionId) -> Result<(), Output> {
        let placed = self.placed(session)?;
        match self.emitted(Emission::ThreadArchive(ThreadArchive_Data {
            server: placed.server,
            session_id: session.clone(),
        }))? {
            Ending_Data::Ended => {}
            Ending_Data::Unended(code) => return Err(Output::Refused(code)),
        }
        let mut working = self.working();
        let position = working
            .matrix
            .sessions
            .0
            .iter()
            .position(|kept| &kept.observed.session_id == session);
        if let Some(position) = position {
            let mut ended = working.matrix.sessions.0.remove(position).observed;
            ended.state = State::Ended;
            ended.presence = Presence::Down;
            self.publish(Told::Changed(ended));
        }
        working.matrix.resets.0.retain(|waiting| waiting != session);
        Self::unfollow(&mut working, session);
        self.keep(&mut working);
        self.held.turns.forget(session);
        Ok(())
    }

    /// A turn the Nexus itself began, by its own Send: the session is
    /// Working from `Sent`, as the harness library moves a state on a prompt
    /// submitted, before its rollout tells it; the change is published, and,
    /// as a row's, writes no file. A reset kept waits for the Rested after
    /// that turn.
    fn sent(&self, session: &SessionId) {
        let mut working = self.working();
        let Some(kept) = working.kept_mut(session) else {
            return;
        };
        let before = kept.observed.clone();
        kept.observed.state = kept
            .observed
            .state
            .after(&Event::PromptSubmitted, &mut kept.work_id_vector);
        if kept.observed != before {
            let after = kept.observed.clone();
            self.publish(Told::Changed(after));
        }
    }

    /// A session that joins the Matrix, in place of the one of its id that was
    /// kept, followed from its start; its joining is published.
    fn joined(
        &self,
        working: &mut Working,
        observed: Observed,
        socket: Socket,
        directory: Directory,
    ) {
        let session = observed.session_id.clone();
        working
            .matrix
            .sessions
            .0
            .retain(|kept| kept.observed.session_id != session);
        working.matrix.sessions.0.push(Kept {
            observed: observed.clone(),
            socket,
            directory,
            offset: Offset(0),
            work_id_vector: Vec::<WorkId>::new(),
        });
        self.follow(working, &session);
        self.keep(working);
        self.publish(Told::Changed(observed));
    }
}

/// The meta signal: a Configure changes the Matrix and keeps it whole where
/// it lives. The file is written first: one that cannot be written is
/// reported, answered `Unconfigured`, and nothing changes. A
/// `Configure.Transcripts` follows again each session Up whose Follow ended
/// on its own. A Follow time of
/// zero or less is not kept: it is reported, answered `Unconfigured`, and
/// nothing changes. A Server time of zero or less is kept, as the Notion
/// draws no refusal of it, and reported: every call to that Server is
/// bounded by it, so none is begun.
impl<Carrying: Emitter> codex_harness::meta::Answering for Codex<Carrying> {
    fn configure(&self, set: &Set) -> Result<Set, codex_harness::meta::Output> {
        if let Set::FollowTime(milliseconds) = set {
            if !milliseconds.is_kept() {
                eprintln!(
                    "Codex Harness Nexus does not keep a Follow time of {}, zero or less: nothing changes",
                    milliseconds.0
                );
                return Err(codex_harness::meta::Output::Unconfigured);
            }
        }
        if let Set::Server(server) = set {
            if server.milliseconds.0 <= 0 {
                eprintln!(
                    "Codex Harness Nexus keeps a Server time of {}, zero or less, on {}: it leaves no call any time, so every emission to it is Unadmitted at once",
                    server.milliseconds.0, server.socket.0
                );
            }
        }
        let mut working = self.working();
        let mut configured = working.matrix.clone();
        let configuration = &mut configured.configuration;
        match set {
            Set::Server(server) => configuration.server = server.clone(),
            Set::Transcripts(transcripts) => configuration.transcripts = transcripts.clone(),
            Set::Latest(latest) => {
                configuration.latests = configuration
                    .latests
                    .with_latest_replacing_model_variant(latest.clone());
            }
            Set::FollowTime(milliseconds) => configuration.milliseconds = *milliseconds,
        }
        if configured.changed_beyond_rows(&working.written) {
            if let Err(error) = self.held.matrix_file.write(&configured) {
                eprintln!("Codex Harness Nexus could not keep its Matrix: {error}");
                return Err(codex_harness::meta::Output::Unconfigured);
            }
            working.written = configured.clone();
        }
        working.matrix = configured;
        if let Set::Transcripts(_) = set {
            self.presented_again(&mut working);
        }
        Ok(set.clone())
    }
}

impl<Carrying: Emitter> MetaAnswering for Codex<Carrying> {
    type Component = CodexHarnessNexus;
    type Query = codex_harness::meta::Input;
    type Response = codex_harness::meta::Output;
    type State = Infallible;
    type Change = Infallible;

    fn answer(&self, query: Self::Query) -> Reply<Self::Response, Infallible, Infallible> {
        Reply::Once(codex_harness::meta::Answerable::answer(&query, self))
    }

    fn subscribed(frame: Frame<Infallible, Infallible>) -> Self::Response {
        match frame {
            Frame::Opened(never) | Frame::Lagged(never) => match never {},
            Frame::Changed(never) => match never {},
        }
    }
}

/// The public socket keeps nobody out: the translator and a caller that
/// reaches the socket directly each have the one authority there is.
impl<Carrying: Emitter> PeerAdmitting for Codex<Carrying> {
    type Authority = ();

    fn translator() {}

    fn peer(&self, _caller: &Caller) {}
}

impl<Carrying: Emitter> PublicServing for Codex<Carrying> {
    type Component = CodexHarnessNexus;
    type Query = codex_harness::signal::Input;
    type Response = Output;
    type Output = Output;
    type State = ObservedSessions;
    type Change = Told;
    type Configuration = Bounds;
    type Authority = ();
    type Grant = ();
    type Input = codex_harness::signal::Input;

    fn configuration(&self) -> Option<Arc<Bounds>> {
        Some(Arc::clone(&self.held.bounds))
    }

    fn admitted(
        &self,
        _authority: &(),
        _caller: &Caller,
        query: codex_harness::signal::Input,
    ) -> Option<((), codex_harness::signal::Input)> {
        Some(((), query))
    }

    /// A Subscribe is answered with the stream of the sessions, opened under
    /// the Matrix's lock on every session as it is; every other input once.
    fn answer(
        &self,
        _grant: (),
        input: codex_harness::signal::Input,
        _configuration: Arc<Bounds>,
    ) -> Reply<Output, ObservedSessions, Told> {
        match input {
            codex_harness::signal::Input::Subscribe => {
                let working = self.working();
                Reply::Subscribed(self.held.subscribers.open(Self::every(&working)))
            }
            other => Reply::Once(codex_harness::signal::Answerable::answer(&other, self)),
        }
    }

    fn carried(&self, _grant: &(), _closing: &Arc<SubscriptionClosing>) -> bool {
        true
    }

    fn answered(output: Output) -> Output {
        output
    }

    /// The first frame is `Subscribed`, once; each told is `Changed` or
    /// `Failed`. The stream never falls behind, so it is never handed the
    /// whole state anew: a `Lagged` frame is not made, and would be read as
    /// the state it carries.
    fn subscribed(frame: Frame<ObservedSessions, Told>) -> Output {
        match frame {
            Frame::Opened(sessions) | Frame::Lagged(sessions) => Output::Subscribed(sessions.0),
            Frame::Changed(Told::Changed(observed)) => Output::Changed(observed),
            Frame::Changed(Told::Failed(failed)) => Output::Failed(failed),
        }
    }
}
