# Codex Harness Nexus 1.3.0

From Notion codex-harness-nexus 1.7.0 (with harness-nexus 1.6.0, translator
0 and capsule-nexus 1.6.0, the Capsule's contract at capsule-nexus 1.3.1). 1.0.0 was drawn whole from 1.1.0 of the Notion, a new version line; 1.1.0 changed its
Latest, its Matrix file and one answer; 1.1.1 was a revision on the audit of
tranche 2. 1.2.0 moves the Matrix file, both signals and the emission: a
Follow carries its own time and ends Quiet; a Server is a socket and the time
a call to it may take, and a kept session stays on its socket; the Matrix
holds the Capsule's Latests and the Follow time; sessions are started so that
Codex asks nothing, and any request it still makes is declined; a Configure
that cannot be kept is Unconfigured; the quota tells its credits and a Redeem
with none is Unredeemable; a turn that failed is told Failed; a subscriber is
given each session's newest alone. A Matrix file of an earlier format is
refused: there is no upgrade. In 1.2.1 its tests move to
codex-harness-nexus-tests, and nothing it does changes. 1.2.2 builds what
codex-harness-nexus 1.6.0 and harness-nexus 1.4.0 change of it, with no
type moving: a Follow time of zero or less is not kept; at its start the
Nexus asks each socket which sessions are loaded before it answers any
input; a Follow sees a rollout created under any day. The subscriber's
mailbox of harness-nexus 1.4.0, the nexus library's, is not built here.
1.2.3 is a revision on the audit of the tranche 2 fixes, with no type
moving: the configuration tool never touches the Nexus's staging file;
every Failed reaches a subscriber; one emission's calls share its one time,
the connect bounded too, and a connection whose call outlasts it is
recycled; what the reader holds of a message is bounded; the translator
forgets what it kept of a thread Codex let go; a HarnessReset follows its
session where no loop does; and the crates keep no surface for tests alone.
1.2.4 builds what codex-harness-nexus 1.7.0 and harness-nexus 1.5.0 change,
on the design questions of that audit, with no type moving: the Follow time
stays, set long, as growth is answered at once; a row writes no file, and at
the start each session's rows after the offset written are read again; the
inputs that act on one session's harness are made in its turn, so a Stop or
an End that crosses a reset holds and a Send goes to the harness brought
up; a session is Working from Sent; only a socket that cannot be reached
puts its sessions Down, one that refuses or answers late leaves them as
they were, and a connection whose call outlasts its time is kept (1.2.3
recycled it); a Follow that ends with no outcome, in any way, reads Down;
the next List, Resume, HarnessReset or Configure.Transcripts follows again
a session whose Follow ended on its own.
1.2.5 takes the real Message and Loom library of message-nexus and the
Capsule at 1.2.4, with no code moving: a `Send` carries a `Message` of a
`Letter`, and the translator writes it as its datom into the turn's text, as
before; the two greetings move with the contracts they import.
1.2.6 writes no staging name in code: the Matrix file is staged, by the Nexus
and by the configuration tool alike, in a file of its own that the
temporary-file library names, in the file's directory; nothing else moves.
1.2.7 builds what harness-nexus 1.6.0 changes, with no type moving: only a
connect that itself fails is `Unadmitted` and puts a socket's sessions Down
(a socket reached that refuses or answers late, to its handshake or to its
list, leaves them as they were); a Server time of zero or less is not kept, as
a Follow time of zero or less is not.
1.2.8 repins the Capsule's contract to capsule-nexus 1.2.5 and `message` and
`loom` to message-nexus `78a777c`, so that the lock holds one revision of each;
no type moves.
1.3.0 is the repin of 82n3: Ethos Zero 52.0.1, signal 18, nexus 0.18, the
translator sub-crates at `ff0629a` (the root held at `6c878ba`), the Capsule
at 1.3.1, harness-nexus-library 1.1.0 and `message` and `loom` from
signal-message-nexus. No type moves, so the Matrix file's format is 1.2.8's and
a file of 1.2.8 reads; the greetings move, since every type now bears a
`Contracted` digest and each `Input` greets with `Greeting`. The emission's ten
request structs lose their `_Data` suffix and are named as the emission is
(`ThreadStart`, `TurnStart`, `Follow` and the rest).

## One Nexus, one translator

The Nexus is a Matrix and the answers over it. It matches on the variants of
its contracts and makes no string: a session's id, a thread's name, a
directory, a model's id, a socket path pass through it unworked. Every effect
is an emission sent to its translator, which holds every word Codex's
app-server and its rollouts are called by and every word they answer with.

```mermaid
flowchart LR
    w["the world: datom"] <--> t["the translator"]
    t <-- "signal, emissions" --> n["the Nexus: the Matrix"]
    t <-- "one lasting WebSocket per socket, each call within the Server's time" --> c["Codex's app-server"]
    t -- "inotify, then reads" --> r["the rollouts under the transcripts"]
```

The contracts are `crates/contract/ethos/{signal,meta,matrix,emission}.ethos`,
generated together into `crates/contract/src/generated/` by Ethos Zero 52.0.1
(`ffd49c2`, the flake's `ethos-zero` input, named by revision). They are the Notion's four Ethos
blocks, with one change: `LoadedList`, `RateLimitsRead` and `ResetConsume`
are written `.{ Server }`, not `.Server`. Ethos Zero refuses the Notion's
text (`Rejected … Conceptual.{ [ 1 1 7 ] Collision.Server }`, since each
carried type is bound to the one outcome of its emission, and the three
carry the same `Server`; audit D1). The meaning is the Notion's; the digest
is not.

The imports are the Notion's: `Unobserved` from nexus; `SessionId State
Tokens Failure Transcripts Offset WorkId Event` from harness-nexus-library
1.1.0 (`66a018e`), whose `State::after` follows the diagram of harness-nexus
1.3.0 strictly (a `Failed` ends a turn as a `TurnEnded` does) and whose
`State::down` rests a session whose harness went down; `Model Directory
Latest Latests ModelId Milliseconds` from the Capsule's contract, a git
dependency on capsule-nexus 1.3.1; `ThreadName` from the Loom's
library, `loom`, and `Message` from the message contract, `message`, both git
dependencies on signal-message-nexus (`865d0e4`: `message` 0.2.0, `loom` 1.3.0). A `Message` is
`Order`, `Question`, `Verbatim`, `Paraphrased`, `Notice` or `Result`, each
holding a `Letter.{ Sender RequestId String }`: the thread it is from, the
request it is, and its words.

## The Latest

A `Latest` is the Capsule's `{ Model ModelId }`: a model, written at any one
of its efforts, and the id Codex is asked for. The Matrix's Configuration
holds the Capsule's `Latests`, one for a variant of Model at most. The id a
model is started with is found by the Capsule's
`Latests::model_id_of_model_variant`, which reads the model's variant alone,
its effort never; `Configure.Latest` sets it by the Capsule's
`Latests::with_latest_replacing_model_variant`, the others retained and the
new one pushed, and the first Matrix folds the Latests it is given through
the same, the last of a variant standing. Neither is written again here.

A model with no Latest is not launched: `Start`, `Resume`, and the
`HarnessReset` of a session whose harness is up, answer `Unlaunchable` before
any emission and change nothing, the Matrix included (a `HarnessReset` that
would only wait is refused too). A `HarnessReset` of a session whose harness
is down answers `Reset` at once: nothing is done, and no Latest is looked up
(audit D7). `Stop`, `End`, `Send`, `Interrupt` and the rest need no id and
are answered all the same.

## The Matrix

One value behind a mutex, kept whole in one signal file
(`codex-harness-matrix.signal`, an archive of `matrix_file::Matrix`) in the
place's state directory: the `Configuration` (the `Server`, a socket and the
`Milliseconds` a call to it may take; the `Transcripts`; the `Latests`; and
the `Milliseconds` a Follow waits, the Follow time), the `Sessions` (each
`Kept`: its `Observed`, the `Socket` it was started on, its `Directory`, the
`Offset` read of its rollout, its work in flight) and the `Resets` waiting
for a session's next Rested. A session outlives a restart of the Nexus.

The file is written whole, beside and then renamed, only for what cannot be
read again (`Matrix::changed_beyond_rows`): a session kept or kept no more,
its harness up or down, its socket and directory, a reset kept or done, a
`Configure`. A row of a rollout, and the Working a `Sent` makes, move the
Matrix in memory alone: a session's state, its tokens, its work in flight and
its offset are written with the next change that cannot be read again. As
the file is the Matrix whole as it then was, the rows it holds and the offset
they were read to agree, so a Nexus that starts from it reads each session's
rows after that offset again and comes to the same state; a subscriber is
told them again, each session's newest, and nothing is written to spare it.
A file that cannot be written is reported on standard error and the Nexus
goes on with the Matrix it holds. A `Configure` is written first: where the
file cannot be written it is reported, answered `Unconfigured`, and nothing
changes.

### A time, above zero: the Follow time and the Server time

Both times are kept only above zero, by one rule written once
(`codex_harness::KeptTime`, on the Capsule's `Milliseconds`; `Timed` finds
the first time of a `Configuration` or a `Set` that is not kept, `Time`
names which). A `Configure.FollowTime` or `Configure.Server` whose time is
zero or less is reported and answered `Unconfigured`, and nothing changes;
`MatrixFile::create` refuses a Matrix with either and writes nothing
(`TimeNotKept`), so the configuration tool refuses it; and `MatrixFile::read`
refuses one too, so a first configuration with either does not start the
Nexus, and the file is left as it is. A Server time of zero or less would
leave no call any time.

### The Follow time, set long

A Follow is answered at once when its rollout grows, whatever its time: the
time bounds only how long a Follow outlasts a session let go (stopped, reset
or ended), and wakes a quiet session once each time it passes, its rollout,
once found, not searched for again. So it is set long (the Notion's by-hand
example is 600000, ten minutes). The time is configured, never written in
code. A Follow waits for its time at most, and a time of zero or less is no
time to wait: it would end every Follow Quiet at once and its loop emit the
next at once. So it is not kept (above).

### One writer, no upgrade

The Nexus alone writes its Matrix file. `codex-harness-configuration` writes
the first one of a place, only where there is none, with every value given
on its command line, both times among them. `MatrixFile::create` first
finds whether anything is at the path, and where it is answers `Present`
and writes nothing. Otherwise it stages the archive in a file of its own in
the file's directory, named by the temporary-file library (`tempfile`, made
only where nothing has the name), links it to the path with
`persist_noclobber`, which the file system refuses where a file came there
meanwhile (`Present`), and the file of its own is removed where it does not
become the file. The Nexus's `write` stages in a file of its own the same
way and renames it over the file. So a tool run against a running Nexus
truncates, renames or removes nothing of the Nexus's. Every change after the
first is a `Configure` on meta. No time is written in code.

A Matrix file of an earlier format is refused when the Nexus opens it
(`MatrixFile::read`, `Unarchived`), and the Nexus does not start; the file is
left as it is. The place is given a new file by the configuration tool, once
the old one is taken away. The nexus library offers no signal file that
begins with the digest of the type it holds (Notion nexus 1.5.0, its last
section): nexus `b066d9d` and signal `1ba7c85` have none, so the file carries
no mark of its format, and an earlier one is told by its failing to restore.
The tests (in codex-harness-nexus-tests) write archives of the 1.1 layout,
with no session, one and three, and none restores as this Matrix. The
1.0-to-1.1 upgrade (`matrix_file::legacy`) is gone.

The Nexus starts from the Matrix file it finds, whatever Latests it holds.

### At its start

Before any input is answered (`Codex::begin`, before either socket is
accepted on), the Nexus emits `LoadedList` to each socket a session is kept
on, as a `List` does (below, "A socket, asked"): each session is Up where
Codex lists it loaded and Down where it does not (its state rests,
`State::down`); a socket that cannot be reached, where the connect itself
fails, loads nothing, so its sessions are Down; one that is reached and
refuses or gives no answer in time, to its handshake or to the list, leaves
them as the file holds them. The Matrix is kept once the lists are applied. Then
each session's rows after the offset written are read again: one Up is
followed from that offset and on, and one Down is followed once, as an
adopted one is, its rows read and then rested (an adopted session read once
and never brought up wrote none of its rows).

The pair launcher starts the translator beside the Nexus, so its socket may
not listen yet when the Nexus begins. An emission no translator took
(`Unobserved::Unsubmitted`) did nothing, so at the start each `LoadedList` is
emitted again, unchanged, after the admission's retry delay, until a
translator takes it (`Codex::reached`); a translator that never comes up ends
the pair, and the Nexus with it. A Nexus that keeps no session emits nothing
at its start.

## Each input, its emissions

| Input | Emissions, in order | In the Matrix | Answer |
|---|---|---|---|
| `Start` | `ThreadStart`; then the session's Follow | joins: Dry, Up, on the socket configured now, offset 0 | `Started`; `Refused.n`; `Unlaunchable`, with no emission, where its model has no Latest |
| `Adopt` | the session's Follow, from offset 0 | joins: Dry, Down, on the socket configured now | `Adopted` |
| `Stop` | `ThreadUnload`, in the session's turn | Down; its state rests (`State::down`); no Follow; its reset kept, if any, dropped | `Stopped`; `Refused.n` |
| `Resume` | `ThreadResume`, in the session's turn; then Follow from the offset kept | Up | `Resumed`; `Refused.n`; `Unlaunchable`, with no emission, where its model has no Latest |
| `HarnessReset` | in the session's turn; Up: its Follow where no loop follows it, then, Rested or Dry: `ThreadUnload`, `ThreadResume` at once; Working, Waiting or Blocked: none now; Down: none | its id joins `Resets` until its next Rested, and leaves it when the reset is done; Down: nothing; Down where the unload is done and the resume fails | `Reset`, when the reset is done or kept, and at once where its harness is down (no Latest looked up); `Refused.n` if the reset at once cannot bring the harness up (`Unobserved` where no outcome came); `Unlaunchable`, with no emission and nothing kept, where its harness is up and its model has no Latest |
| `End` | `ThreadArchive`, in the session's turn | leaves; a last `Changed` tells it `Ended` | `Ended`; `Refused.n` |
| `List` | `LoadedList`, to each socket a session is kept on, within the time configured now (as at the start) | as a socket asked tells (below); each session Up and not followed is followed again | `Listed`, every session kept |
| `Subscribe` | none | none | `Subscribed`, once, then `Changed` and `Failed` |
| `Send` | `TurnStart`, in the session's turn | Working from `Sent` (`State::after` on `PromptSubmitted`), published, before the rollout tells it; no file written | `Sent`; `Down` where its harness is down |
| `Interrupt` | `TurnInterrupt`, in the session's turn | none | `Interrupted`; `Down` where its harness is down |
| `Meter` | `RateLimitsRead`, to the Server configured now | none | `Metered` |
| `Redeem` | `ResetConsume`, to the Server configured now | none | `Redeemed`; `Unredeemable` where there is none to redeem; `Refused.n` |

An input that names a session not kept answers `Unknown`, before any
emission (and before `Unlaunchable`). A refusal from Codex is `Refused.<its JSON-RPC error code>`; an
emission with no outcome is `Unobserved` with what the lane says. The
Matrix keeps the socket a session was started on, so a `Configure.Server`
moves only the sessions started after it to its socket; every call, to a
kept session's socket or the one configured now, is made within the time
configured now. A `Failed` is told to subscribers when a rollout row tells a
turn failed (below); it is no answer to an input.

### A socket, asked which sessions are loaded

At the start and at each `List`, each socket a session is kept on is asked
(`LoadedList`), and answers for its own sessions alone:

| What the socket answers | Its sessions |
|---|---|
| `Loaded` | Up where listed, Down where not |
| it cannot be reached: `Unobserved.Rejected.Unadmitted` (the connect itself failed within the time: nothing was done) | Down: nothing is loaded there |
| it is reached and refuses (`Unlisted.n`, at the list or at the `initialize`), refuses the upgrade, gives no answer in time (`Unanswered`, at the handshake or at any page), or the emission goes otherwise unobserved (`Unsubmitted`, `Undecodable`) | as they were, reported on standard error |

A session Up, whether listed so or as it was, that no loop follows is
followed again.

### Each session's turn

The inputs that act on one session's harness, `Stop`, `Resume`,
`HarnessReset`, `End`, `Send` and `Interrupt`, and a reset kept that comes
due, are made in the session's turn (`Turns`, one lock for each session,
taken before the Matrix's and never while it is held): one after another,
each with its emissions whole. So a reset begun, its harness down and then
up, is crossed by nothing: a `Stop` or an `End` that comes meanwhile is made
once the reset is done, and holds (the session Down, or kept no more, in
Codex as here); a `Send` that comes meanwhile goes to the harness brought
up, and no turn is begun on the one going down. A turn is forgotten with the
session's `End`; whoever waited on it finds the session `Unknown`.

## Following

```mermaid
flowchart TB
    u["a session's harness is Up"] --> f["its loop emits Follow: transcripts, session, offset, the Follow time configured now"]
    f --> t["the translator waits, for that time at most, until the rollout is longer than the offset, reads to the last whole line"]
    t --> e["Followed: its events, the new offset"]
    t --> q["Quiet: the time passed with no growth; nothing changes, no offset is kept"]
    e --> s["each event: State::after, tokens from ContextSize; work in flight kept in Kept"]
    s --> p["each change of state, tokens or presence: Changed to every subscriber; a Failed event: Failed beside it"]
    s -- "its harness up, the session kept" --> f
    q -- "its harness up, the session kept" --> f
    q -- "otherwise" --> x["the loop ends: no Follow outlasts a session let go by more than its time"]
    t --> n["no outcome, in any way: the session is Down, until a List finds it loaded"]
    t --> g["Unfollowed: the loop ends, its harness still up"]
    g -- "the next List, Resume, HarnessReset or Configure.Transcripts" --> f
```

A session's loop is a thread of its own, holding one Follow outstanding. Each
Follow carries the Follow time configured now (`Configure.FollowTime`). A
Follow that grows answers `Followed` at once; one whose time passes with no
growth answers `Quiet`: nothing changes and no offset is kept, and the loop
emits the next Follow only while its epoch is current, the session is kept
and its harness is up; otherwise it ends. So a Follow of a session taken
down by `Stop` or `End`, or of an adopted id whose rollout never comes, ends
within its time, its thread with it. Each loop has an epoch; a Stop, an End,
a Resume, or a List that finds the harness gone makes it stale, and a Follow
that answers late is dropped unread, to be read again from the offset kept.

A Follow that ends with no outcome while its loop is current, in whatever
way (`Unanswered`, `Unsubmitted`, `Rejected`), tells that the connection
holding the session's thread is gone, or that the translator is (either way
Codex unloaded the thread): the session is Down, its state rests
(`State::down`), the Matrix is kept and the change published at once, with
no List; a `Send` or an `Interrupt` then answers `Down`, until a `List`
finds it loaded. Following has no outcome of its own for it. A Follow that
is `Unfollowed` ends the loop (reported on standard error), its harness
still up, and the session is followed again by the next `List`, `Resume`,
`HarnessReset` or `Configure.Transcripts` that finds it Up and not
followed, and by nothing sooner. An adopted session, Down, is followed once
from offset 0, its state read, and then rested.

A `HarnessReset` is decided in the session's turn under one hold of the
Matrix: its session's presence and state are read, the session is followed
where no loop follows it (a loop that ended on an `Unfollowed`, say, so its
next Rested is seen), and the reset is either done at once (Rested or Dry)
or its id pushed onto `Resets`, so a Follow that brings the session to
Rested in between cannot leave it waiting a turn more. A Followed is taken
whole: a reset kept is due where the state after its last event is Rested.
The loop that applies it then takes the session's turn and does the reset
where it is still in `Resets`, the session kept, Up and resting: a Stop or
an End that came first holds, and a turn a `Send` began meanwhile keeps it
waiting, as the session is Working from `Sent`. It emits `ThreadUnload` and
`ThreadResume`, the id leaves `Resets`, and the loop goes on. A reset due
whose model has no Latest by then is dropped from `Resets`, which is kept,
and reported on standard error. No `Changed` tells it: nothing of the session changed, a
`Changed` is published only for what is new, and the Notion has no other
output that tells a dropped reset (a `Failed` is the error a harness
exposed). A reset, at once or due, whose `ThreadUnload` is done and whose
`ThreadResume` fails or goes unobserved leaves the session Down, kept and
published by its `Changed`.

## Subscribing

`Subscribe` is answered with a stream of this repository's own
(`Subscribers::open`), opened under the Matrix's lock on every session as it
is: `Subscribed` once, then each `Told`, `Changed.Observed` or
`Failed.{ SessionId Failure }`. Every telling is made under the same lock, so
a stream misses nothing told after it opened. Each subscriber has a mailbox
that keeps, for each session, the newest `Changed` it has not yet taken, in
place of the one before it and in the turn the first came: a subscriber
that has not taken a session's last `Changed` is given that session's newest
alone, no change queues, and no number bounds it. Every `Failed` is kept, in
the turn it came, and a newer one replaces none: harness-nexus 1.3.0 gives
"newest alone" for `Changed` only, and each failure's text reaches the
subscriber. A stream
is never handed the whole state anew: no `Lagged` is made. The state a
subscriber folds is `ObservedSessions`; a `Changed` replaces the session it
is of, joins it, or (state `Ended`) removes it, and a `Failed` changes no
session.

The nexus library's `Publisher` (nexus `b066d9d`) keeps the last *n* changes
and hands a subscriber further behind the whole state as `Lagged`; it has no
newest-of-each-session mailbox, so it is not used here, and no shared change
was made to nexus-serving, whose `Reply::Subscribed` takes any stream of
frames.

## The translator

One lasting connection per socket: a WebSocket over the Unix socket (a client
upgrade, then one JSON-RPC message to each text frame), opened on the first
emission that needs it, `initialize`d and `initialized` once, and kept open,
because a thread stays loaded on Codex's server only while some connection
subscribes to it. A thread of its own reads every frame, hands each answer to
its waiter by id, answers each ping, drops each notification, and declines
each request of the server's at once with a JSON-RPC error under the
request's own id (code -32601, a method the client does not answer), which
Codex reads, for an approval, as the approval denied. If the connection
breaks, the waiters are told (`Unanswered`) and the next emission
reconnects.

Every emission carries its `Server`, a socket and the `Milliseconds`
configured now, and has that one time from its beginning
(`codex::Deadline`, `connection::Calls`): every call it makes shares it, so
the pages of a `LoadedList`, or the `thread/read` and `turn/interrupt` of a
`TurnInterrupt`, take no longer together than the Server's time. Each read,
write and connect is bounded by what is left of it: the connect by the
socket's send timeout, which a Unix socket's connect waits by when the
listener's backlog is full; the upgrade's write and read; each request's
write; and the wait for each answer. None is begun once the time is spent.
Only the connect itself failing, or begun with no time left, is
`Rejected.Unadmitted`, as nothing was done. Every failure after the socket is
reached is `Unanswered`, or Codex's own refusal with its code: a refused or
late upgrade, a late or refused `initialize`, the time spent between the
handshake's steps or before a request is written, a connection broken, an
answer that does not come in time (its waiter forgotten; the call may have
been made). A call
whose answer outlasts the time is `Unanswered`, its waiter forgotten, and
the connection is kept: shutting it would make Codex unload every thread it
holds, putting each session Down, and a socket that answers late is not one
that cannot be reached (codex 1.7.0; 1.2.3 recycled it). Its answer, when it
comes, has no waiter and is dropped. A request that cannot be written whole
leaves a part of a frame on the connection, which carries nothing after it:
that connection is recycled, marked used no more and shut, its reader tells
its other waiters, Codex unloads the threads it held (each one's Follow is
told, below), and the next emission opens a new one. No lock is
held while a connection opens: the open connections are looked up under a
lock that is taken again only to keep the new one (where another emission
opened one to the same socket meanwhile, that one is kept and the new one,
holding no thread, is shut), so one hung app-server holds back no emission
to another. A write the connection makes of its own, a pong or a declining,
is bounded by the Server's time when it opened.

No message from Codex is held longer than a signal can be
(`signal::MAXIMUM_SIGNAL_BYTES`, the signal's own maximum, given to
`framing::receive` as its bound): a frame that states more, whole or with
the fragments before it, is read and dropped without being held, reported on
standard error, and the call it answered is `Unanswered` at its time.

Every word of Codex's interface is written once, in the translator: each
method in the function of its call; each field in a typed params struct
(`OnThread` holds `threadId` once for every call about a thread;
`ThreadSettings`, `InDirectory`, `WithTurns`, `OfTurn`, `TurnInput`, `Page`,
`Idempotent`, `Initialize`), serialized by serde; the JSON-RPC envelope
(`Request`, `Notification`, `Declining`); `DECLINED`; and the name the
translator gives itself (`connection::CLIENT`, the `clientInfo.name`, the
host of the upgrade and the head of each idempotency key).

Every thread is begun and brought up so that Codex asks nothing of it:
`thread/start` and `thread/resume` carry `approvalPolicy: never`. The sandbox
is Codex's own configuration's.

A thread a connection started or resumed is held by it until Codex lets it
go (`thread/unsubscribe`, `thread/archive`): then no connection holds it and
its rollout is remembered no more, so nothing the translator keeps of a
thread outlives its unloading or its end. Each connection has a pipe whose
write end it closes when it breaks, and the read end is kept for every thread
it holds (`Connection::holding`). When the connection breaks, Codex unloads
those threads, and each one's Follow, waiting on that pipe, ends with no
outcome, `Unanswered`, as an emission whose call may have been made does
(the shared serving answers it nothing): the Nexus hears it as its session
going Down.

| Emission | Codex's method | Parameters |
|---|---|---|
| `ThreadStart` | `thread/start` | `model` (the id of the Latest of the model's variant), `cwd`, `config.model_reasoning_effort` (the model's effort word), `approvalPolicy: never`; answers `thread.id` |
| `ThreadResume` | `thread/resume` | `threadId`, `model`, `config.model_reasoning_effort`, `approvalPolicy: never` |
| `ThreadUnload` | `thread/unsubscribe` | `threadId` (any status answered is `Stopped`) |
| `ThreadArchive` | `thread/archive` | `threadId` |
| `LoadedList` | `thread/loaded/list` | `cursor`, followed to the last page |
| `TurnStart` | `turn/start` | `threadId`, one `text` item holding the Message, its Letter and all, as its datom |
| `TurnInterrupt` | `thread/read` (`includeTurns`), then `turn/interrupt` | `threadId`, `turnId` of the turn `inProgress`; none running is `Interrupted` |
| `RateLimitsRead` | `account/rateLimits/read` | none; each of `rateLimits.primary` and `secondary` with its length and reset time is a `Window`; `Credits` is `rateLimitResetCredits.availableCount` |
| `ResetConsume` | `account/rateLimitResetCredit/consume` | `idempotencyKey`, fresh each time; `reset` and `alreadyRedeemed` are `Redeemed`; `noCredit` and `nothingToReset` are `Unredeemable`, as Codex gives no code for them; an outcome word not known here is reported on standard error and is no outcome, `Unanswered` (the call was made; what it did is not known) |
| `Follow` | none: the rollout | see below; it waits its own `Milliseconds` at most |

The effort is not a field of `thread/start` or `thread/resume` in Codex's
protocol; it is the configuration `model_reasoning_effort`, which the
app-server reads from each request's `config` (checked against a private
app-server: the thread answers `reasoningEffort: xhigh`). The key and the
words (`low`, `medium`, `high`, `xhigh`, `max`, `ultra`) are the Capsule's
(`capsule::effort::CODEX_EFFORT_CONFIGURATION_KEY`, `Model::effort_word`),
written there alone.

How a call ends: Codex answers, the emission's own outcome; Codex refuses with
a JSON-RPC error, `Un…` with its code and no other number (`Unfollowed.<errno>`
is the one place where there is no code of Codex's); the socket cannot be
reached within the time, no outcome, `Rejected.Unadmitted`, and this alone;
the socket is reached and does not take the upgrade, does not answer the
`initialize`, the time is spent mid-handshake or before a request is written,
the connection breaks after the request was written, the answer cannot be
read, or it does not come within the time, no outcome, `Unanswered` (or
Codex's refusal, with its code, where Codex refused).

`Follow` finds the rollout under the transcripts as
`YYYY/MM/DD/rollout-<timestamp>-<thread id>.jsonl`, one way: the transcripts
are walked for the file whose name ends in the thread's id. Once found, its
path is remembered, by the transcripts and the session, until Codex lets the
thread go (`rollout::forget`, on a `ThreadUnload` or `ThreadArchive` done),
and no later Follow of the session walks the tree again: it watches that
file alone (inotify, `MODIFY`). The depth of the day's directory, and how a
rollout's name begins and ends, are Codex's own layout, words of its
interface written once, in `rollout`. While it is not found, the Follow
watches what it can be created in, the transcripts and every year, month and
day under them, the newest and the older (`CREATE`, `MOVED_TO`), or the
nearest directory above the transcripts while they do not exist, and looks
again, watching anew every directory there is then, after each wake: a
rollout created under any day, or a day created under any month, is seen
while the Follow waits. A
remembered rollout that can no longer be read is forgotten, to be found
again. The Follow waits until the rollout is longer than the offset by a
whole line, or until its time has passed, whichever is first, finding the
rollout included: the time passing is `Quiet`. It reads to the last newline,
and reads each line into a row type of the translator's own, by
`payload.type`. Each wait is a `poll`, with the time left as its timeout, of
the inotify descriptor beside the read end of the pipe of the connection
holding the thread, where one holds it. Each wait has an inotify descriptor
made anew, so what woke the last one is never read: it is dropped with it,
and no buffer is sized for it. What the rollout holds already is
read though that connection broke.

| Row | Event |
|---|---|
| `task_started` | `PromptSubmitted` |
| `token_count`, `info.last_token_usage.input_tokens` (`info` may be null) | `ContextSize` |
| `task_complete` | `TurnEnded` |
| `task_complete` carrying `payload.error` | `Failed`, with the text of `error.message`: the turn's end |
| `turn_aborted` | `Interrupted` |

and drops every other row. A rollout that cannot be read is `Unfollowed` with
the operating system's error number.

## Sockets, bounds

The shared serving does both sockets. The bare contract is the call on each
(`Enveloping` is the identity, as the Communication Nexus's: no Caller, no
`Failed` string). The public socket's transport bounds are the pair's
admission; nobody is kept out of it. The meta socket carries `Configure`
only: `Server` (the socket sessions are started on from now, and the time
every emission is made within, above zero: one of zero or less is
`Unconfigured`), `Transcripts`, `Latest` (it replaces the Latest
of its model's variant and pushes the new one) and `FollowTime` (above zero as well). Each is answered `Configured` once
the file is written, or `Unconfigured`, with nothing changed, where it cannot
be. A `Configure.Transcripts` follows again each session Up that no loop
follows, under the transcripts configured now.

## Surface

The crates expose no surface for tests alone: the Nexus is read through its
own Signal (a `Subscribe` opens on every session as it is, a `List` asks
Codex) and its Matrix file, its loops through the Follows they emit, and the
translator through its emissions. A fake app-server's framing, a server's
unmasked frames, is the tests repository's (codex-harness-nexus-tests).

## Not done

- The subscriber's mailbox is this repository's own (see "Subscribing"), not
  the nexus library's of Notion nexus 1.6.0, which harness-nexus 1.5.0 names.
- The Matrix file carries no digest of the type it holds; see "One writer,
  no upgrade".
- The Matrix file's name (`MATRIX_FILE_NAME`) is still written here
  (the staging name is the temporary-file library's, as of 1.2.6). nexus-exchange names a Nexus's
  file after it (`MemoryNaming`, `<name>.memory`), but moving to it moves
  every deployed place's file, and the Claude Harness Nexus's with it: a
  decision for design.
- `TurnInterrupt` reads the whole thread (`thread/read`, `includeTurns`),
  which Codex marks deprecated for long threads. A thread whose history is
  longer than a signal is dropped at the reader, and the interrupt is
  `Unanswered` at its time; the connection is kept. Codex's
  `thread/turns/list` would read the turns alone; the Notion names
  `thread/read`.
