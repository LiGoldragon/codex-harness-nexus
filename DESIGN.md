# Codex Harness Nexus 1.1.1

From Notion codex-harness-nexus 1.2.0 (with harness-nexus 1.2.0, translator
0.2.0 and capsule-nexus 1.5.0). 1.0.0 was drawn whole from 1.1.0 of the
Notion, a new version line; 1.1.0 changes its Latest, its Matrix file and one
answer, and keeps the rest. 1.1.1 is a revision on the audit of tranche 2,
toward Notion codex-harness-nexus 1.3.0 and harness-nexus 1.3.0: the strict
state transitions, a broken connection told as its sessions going Down, a
List that survives a lost Server, resets decided under one lock, the Matrix
written only on change, and a rollout found once.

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
    t <-- "one lasting WebSocket per Server" --> c["Codex's app-server"]
    t -- "inotify, then reads" --> r["the rollouts under the transcripts"]
```

The contracts are `crates/contract/ethos/{signal,meta,matrix,emission}.ethos`,
generated together into `crates/contract/src/generated/`. They are the
Notion's four Ethos blocks, with one change: `LoadedList`, `RateLimitsRead`
and `ResetConsume` are written `.{ Server }`, not `.Server`. Ethos Zero
refuses an emission that carries the same type as another (`Collision.Server`,
since each carried type is bound to the one outcome of its emission), and the
three carry the same `Server`. The meaning is the Notion's; the digest is not.

The imports are the Notion's: `Unobserved` from nexus; `SessionId State
Tokens Failure Transcripts Offset WorkId Event` from harness-nexus-library
1.0.2 (`1baa0d9`), whose `State::after` follows the diagram of harness-nexus
1.3.0 strictly and whose `State::down` rests a session whose harness went
down; `Model Directory Latest ModelId` from the Capsule's contract;
`ThreadName` from the Capsule repository's `loom`; `Message` from its
`message`. The three are git dependencies on capsule-nexus 1.2.3
(`7710542`).

## The Latest

A `Latest` is the Capsule's `{ Model ModelId }`: a model, written at any one
of its efforts, and the id Codex is asked for. The Matrix holds them in the
Configuration, one for a variant of Model at most. The lookup reads the
model's variant alone, its effort never (`Matrix::model_id`, in
`codex-harness-nexus-wire`), and `Configure.Latest` replaces the Latest of
its variant whatever the effort either is written at, the others retained
and the new one pushed (`Matrix::with_latest`); the configuration tool and
the upgrade fold their Latests through the same, the last written standing.
The Capsule's own lookup is on its `Latests`, a type this Matrix does not
hold (its Ethos keeps `⟦ Latest ⟧`), so the one lookup is written here, once.

A model with no Latest is not launched: `Start`, `Resume` and `HarnessReset`
answer `Unlaunchable` before any emission and change nothing, the Matrix
included (a `HarnessReset` that would only wait is refused too, and a
session whose harness is down is not excepted). `Stop`, `End`, `Send`,
`Interrupt` and the rest need no id and are answered all the same. The Nexus
no longer needs a Latest for every model to start: the configuration holds
what it holds.

## The Matrix

One value behind a mutex, kept whole in one signal file
(`codex-harness-matrix.signal`, an archive of `matrix_file::Matrix`) in the
place's state directory: the `Configuration` (`Server`, `Transcripts` and one
Latests, one for a variant of `Model` at most), the `Sessions` (each `Kept`: its `Observed`, the
`Server` it was started on, its `Directory`, the `Offset` read of its
rollout, its work in flight) and the `Resets` waiting for a session's next
Rested. A session outlives a restart of the Nexus. The file is written whole,
beside and then renamed, before each answer, and after each Follow applied,
only where the Matrix tells more than the file beyond the offsets
(`Matrix::changed_beyond_offsets`: the configuration, the sessions, each one's
state, tokens, presence, Server, directory and work in flight, the resets).
A Follow whose rows changed nothing costs no write; its offset is written
with the next change of anything else, and a Nexus that stops before then
reads those rows again from the offset written, where they change nothing
again. A file that cannot be written is reported on standard error and the
Nexus goes on with the Matrix it holds: the meta signal has no
`Unconfigured` to say so with.

The Nexus starts from the Matrix file it finds, whatever Latests it holds
(`codex-harness-configuration` writes it, keeping the sessions of a file that
is there). A session kept up is followed again when the Nexus starts.

### The file is upgraded on open

The 1.0.0 file kept each Latest as one of eight variants holding an id, paired
with the eight of Model. `MatrixFile::open`, which the Nexus starts with,
reads the archive as the current Matrix and, if it is not one, as the 1.0.0's
(its types are kept, read only, in `matrix_file::legacy`); each old Latest of
a variant becomes `{ that variant at its lowest effort, its id }` (`Low`, the
lowest of both effort types: the old Latest said no effort, and the effort is
never read in the lookup), the sessions and the resets are kept, and the file
is written again whole in the current format, once. A file with no Latest is
upgraded all the same. The current format is tried first; an old archive
holding Latests is not one of it (the tests write old archives with ids of
inline and of longer lengths, and none restores as the current Matrix), but
the two are told apart by trial and not by a marker in the file.

## Each input, its emissions

| Input | Emissions, in order | In the Matrix | Answer |
|---|---|---|---|
| `Start` | `ThreadStart`; then the session's Follow | joins: Dry, Up, on the Server configured now, offset 0 | `Started`; `Refused.n`; `Unlaunchable`, with no emission, where its model has no Latest |
| `Adopt` | the session's Follow, from offset 0 | joins: Dry, Down, on the Server configured now | `Adopted` |
| `Stop` | `ThreadUnload` | Down; its state rests (`State::down`); no Follow | `Stopped`; `Refused.n` |
| `Resume` | `ThreadResume`; then Follow from the offset kept | Up | `Resumed`; `Refused.n`; `Unlaunchable`, with no emission, where its model has no Latest |
| `HarnessReset` | Rested or Dry and Up: `ThreadUnload`, `ThreadResume` at once; Working, Waiting or Blocked: none now | its id joins `Resets` until its next Rested; Down: nothing; Down where the unload is done and the resume fails | `Reset`, when the reset is done or kept; `Refused.n` (or `Unobserved`) if the reset at once fails; `Unlaunchable`, with no emission and nothing kept, where its model has no Latest |
| `End` | `ThreadArchive` | leaves; a last `Changed` tells it `Ended` | `Ended`; `Refused.n` |
| `List` | `LoadedList`, to each Server a session is kept on | Up where Codex lists it loaded, Down where not; a Server that cannot be listed (refusing, or not reached) is reported and lists nothing, so its sessions are Down | `Listed` |
| `Subscribe` | none | none | `Subscribed`, then `Changed` |
| `Send` | `TurnStart` | none | `Sent`; `Down` where its harness is down |
| `Interrupt` | `TurnInterrupt` | none | `Interrupted`; `Down` where its harness is down |
| `Meter` | `RateLimitsRead`, to the Server configured now | none | `Metered` |
| `Redeem` | `ResetConsume`, to the Server configured now | none | `Redeemed` |

An input that names a session not kept answers `Unknown`, before any
emission (and before `Unlaunchable`). A refusal from Codex is `Refused.<its JSON-RPC error code>`; an
emission with no outcome is `Unobserved` with what the lane says. `Failed` is
declared, as the Notion has it, and nothing produces it: no row of the
rollout table is a failure, and `Event::Failed` is never made. The Matrix
keeps the Server a session was started on, so a `Configure.Server` moves only
the sessions started after it.

## Following

```mermaid
flowchart TB
    u["a session's harness is Up"] --> f["its loop emits Follow: transcripts, session, offset"]
    f --> t["the translator waits until the rollout is longer than the offset, reads to the last whole line"]
    t --> e["Followed: its events, the new offset"]
    e --> s["each event: State::after, tokens from ContextSize; work in flight kept in Kept"]
    s --> p["each change of state, tokens or presence: Changed to every subscriber"]
    s --> f
```

A session's loop is a thread of its own, holding one Follow outstanding. Each
loop has an epoch; a Stop, an End, a Resume, or a List that finds the harness
gone makes it stale, and a Follow that answers late is dropped unread, to be
read again from the offset kept.

A Follow that goes unanswered while its loop is current tells that the
connection holding the session's thread broke, or that the translator is
gone (either way Codex unloaded the thread): the session is Down, its state
rests (`State::down`), the Matrix is kept and the change published at once,
with no List; a `Send` or an `Interrupt` then answers `Down`. A Follow that
is `Unfollowed`, or unobserved in any other way, ends the loop (reported on
standard error), and a `List` that finds the session Up sets it going again.
An adopted session, Down, is followed once from offset 0, its state read,
and then rested.

A `HarnessReset` is decided under one hold of the Matrix: its session's
presence and state are read, and it is either done at once (Rested or Dry)
or its id pushed onto `Resets`, so a Follow that brings the session to
Rested in between cannot leave it waiting a turn more. A reset that waits is
done by the loop that applies the event bringing the session to Rested: it
emits `ThreadUnload` and `ThreadResume`, and the loop goes on. A reset due
whose model has no Latest by then is dropped from `Resets`, reported on
standard error, and the session's `Changed` published. A reset, at once or
due, whose `ThreadUnload` is done and whose `ThreadResume` fails or goes
unobserved leaves the session Down, kept and published by its `Changed`.

## Subscribing

`Subscribe` is answered with a stream: `Reply::Subscribed(Publisher::open())`.
The state is `ObservedSessions`, every session as it is; a change is one
`Observed`, which replaces the session it is of, joins it, or (state `Ended`)
removes it. `Opened` and `Lagged` are `Subscribed`; each change is `Changed`.
The Publisher keeps the last 256 changes (`SUBSCRIBER_CAPACITY`, the Nexus's
own: the Notion sets none). The Matrix holds each session's `Observed` too: a
second copy of what the Publisher holds, kept in agreement at the one place
that publishes.

## The translator

One lasting connection per Server: a WebSocket over its Unix socket (a client
upgrade, then one JSON-RPC message to each text frame), opened on the first
emission that needs it, `initialize`d and `initialized` once, and kept open,
because a thread stays loaded on Codex's server only while some connection
subscribes to it. A thread of its own reads every frame, hands each answer to
its waiter by id, answers each ping, and drops each notification and each
request of the server's. If the connection breaks, the waiters are told
(`Unanswered`) and the next emission reconnects.

A thread a connection started or resumed is held by it until Codex lets it
go (`thread/unsubscribe`, `thread/archive`). Each connection has a pipe whose
write end it closes when it breaks, and the read end is kept for every thread
it holds (`Connection::holding`). When the connection breaks, Codex unloads
those threads, and each one's Follow, waiting on that pipe, ends with no
outcome, `Unanswered`, as an emission whose call may have been made does
(the shared serving answers it nothing): the Nexus hears it as its session
going Down.

| Emission | Codex's method | Parameters |
|---|---|---|
| `ThreadStart` | `thread/start` | `model` (the id of the Latest of the model's variant), `cwd`, `config.model_reasoning_effort` (the model's effort word); answers `thread.id` |
| `ThreadResume` | `thread/resume` | `threadId`, `model`, `config.model_reasoning_effort` |
| `ThreadUnload` | `thread/unsubscribe` | `threadId` (any status answered is `Stopped`) |
| `ThreadArchive` | `thread/archive` | `threadId` |
| `LoadedList` | `thread/loaded/list` | `cursor`, followed to the last page |
| `TurnStart` | `turn/start` | `threadId`, one `text` item holding the Message as its datom |
| `TurnInterrupt` | `thread/read` (`includeTurns`), then `turn/interrupt` | `threadId`, `turnId` of the turn `inProgress`; none running is `Interrupted` |
| `RateLimitsRead` | `account/rateLimits/read` | none; each of `rateLimits.primary` and `secondary` with its length and reset time is a `Window`; `Resets` is `rateLimitResetCredits.availableCount` |
| `ResetConsume` | `account/rateLimitResetCredit/consume` | `idempotencyKey`, fresh each time; `reset` and `alreadyRedeemed` are `Redeemed`; `noCredit` and `nothingToReset` are `Unredeemed.0` |
| `Follow` | none: the rollout | see below |

The effort is not a field of `thread/start` or `thread/resume` in Codex's
protocol; it is the configuration `model_reasoning_effort`, which the
app-server reads from each request's `config` (checked against a private
app-server: the thread answers `reasoningEffort: xhigh`). The key and the
words (`low`, `medium`, `high`, `xhigh`, `max`, `ultra`) are the Capsule's
(`capsule::effort::CODEX_EFFORT_CONFIGURATION_KEY`, `Model::effort_word`),
written there alone.

How a call ends: Codex answers, the emission's own outcome; Codex refuses with
a JSON-RPC error, `Un…` with its code and no other number (`Unredeemed.0` and
`Unfollowed.<errno>` are the two places where there is no code of Codex's);
the Server cannot be reached or does not take the upgrade, no outcome,
`Rejected.Unadmitted`; the connection breaks after the request was written,
or the answer cannot be read, no outcome, `Unanswered`.

`Follow` finds the rollout under the transcripts as
`YYYY/MM/DD/rollout-<timestamp>-<thread id>.jsonl`, one way: the transcripts
are walked for the file whose name ends in the thread's id. Once found, its
path is remembered, by the transcripts and the session, for the translator's
life, and no later Follow of the session walks the tree again: it watches
that file alone (inotify, `MODIFY`). While it is not found, the Follow
watches only what it can be created in, the transcripts and their newest
year, month and day (`CREATE`, `MOVED_TO`), or the nearest directory above
the transcripts while they do not exist, and looks again after each wake. A
remembered rollout that can no longer be read is forgotten, to be found
again. The Follow waits until the rollout is longer than the offset by a
whole line; reads to the last newline; reads each line into a row type of
the translator's own, by `payload.type`. Each wait is a `poll` of the
inotify descriptor beside the read end of the pipe of the connection holding
the thread, where one holds it. What the rollout holds already is read
though that connection broke.

| Row | Event |
|---|---|
| `task_started` | `PromptSubmitted` |
| `token_count`, `info.last_token_usage.input_tokens` (`info` may be null) | `ContextSize` |
| `task_complete` | `TurnEnded` |
| `turn_aborted` | `Interrupted` |

and drops every other row. A rollout that cannot be read is `Unfollowed` with
the operating system's error number.

## Sockets, bounds

The shared serving does both sockets. The bare contract is the call on each
(`Enveloping` is the identity, as the Communication Nexus's: no Caller, no
`Failed` string). The public socket's transport bounds are the pair's
admission; nobody is kept out of it. The meta socket carries `Configure`
only; a `Configure.Latest` replaces the Latest of its model's variant and
pushes the new one.

## Not done

- `thread/start` carries no approval policy or sandbox: Codex's own
  configuration decides, and a thread that asks for an approval waits for one
  no connection of this Nexus answers (a request of the server's is dropped).
- No timeout bounds a request to Codex: a server that never answers holds the
  emission's thread until the connection breaks.
- A session kept Up when the pair last ended is followed again when it
  starts, though the translator that held its thread is gone: it is Down
  only once a List finds it so.
- A Follow of a session whose harness was taken down by `Stop` or `End`, or
  of an adopted id whose rollout never comes, waits in the translator, its
  Nexus thread with it, until the rollout grows or the connection that held
  the thread breaks. A Follow time, in 1.2.0, gives it an end.
- A rollout created in a directory older than the newest day is not seen
  until the Follow is emitted again: Codex creates a rollout under the day it
  is begun.
