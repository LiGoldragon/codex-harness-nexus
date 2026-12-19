# Codex Harness Nexus 1.0.0

Drawn whole from Notion codex-harness-nexus 1.1.0 (with harness-nexus 1.2.0
and translator 0.2.0), a new version line: nothing of the implementation it
replaces is kept.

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
1.0.0; `Model Directory Latest ModelId` from the Capsule's contract (and its
`EVERY_MODEL`, `Model::is_latest` and `Latest::model_id`, reused);
`ThreadName` from the Capsule repository's `loom`; `Message` from its
`message`. The three are path dependencies until the Capsule's 1.1.0 is
pushed.

## The Matrix

One value behind a mutex, kept whole in one signal file
(`codex-harness-matrix.signal`, an archive of `matrix_file::Matrix`) in the
place's state directory: the `Configuration` (`Server`, `Transcripts` and one
`Latest` for every `Model`), the `Sessions` (each `Kept`: its `Observed`, the
`Server` it was started on, its `Directory`, the `Offset` read of its
rollout, its work in flight) and the `Resets` waiting for a session's next
Rested. A session outlives a restart of the Nexus. The file is written whole,
beside and then renamed, before each answer that changed the Matrix, and
after each Follow applied. A file that cannot be written is reported on
standard error and the Nexus goes on with the Matrix it holds: the meta
signal has no `Unconfigured` to say so with.

The Nexus starts only from a complete Matrix, one `Latest` for every Model,
which `codex-harness-configuration` writes (keeping the sessions of a file that
is there) and `read_complete` checks. A session kept up is followed again
when the Nexus starts.

## Each input, its emissions

| Input | Emissions, in order | In the Matrix | Answer |
|---|---|---|---|
| `Start` | `ThreadStart`; then the session's Follow | joins: Dry, Up, on the Server configured now, offset 0 | `Started`; `Refused.n` |
| `Adopt` | the session's Follow, from offset 0 | joins: Dry, Down, on the Server configured now | `Adopted` |
| `Stop` | `ThreadUnload` | Down; its state rests (`State::down`); no Follow | `Stopped`; `Refused.n` |
| `Resume` | `ThreadResume`; then Follow from the offset kept | Up | `Resumed`; `Refused.n` |
| `HarnessReset` | Rested or Dry and Up: `ThreadUnload`, `ThreadResume` at once; Working, Waiting or Blocked: none now | its id joins `Resets` until its next Rested; Down: nothing | `Reset`; `Refused.n` if the reset at once is refused |
| `End` | `ThreadArchive` | leaves; a last `Changed` tells it `Ended` | `Ended`; `Refused.n` |
| `List` | `LoadedList`, to each Server a session is kept on | Up where Codex lists it loaded, Down where not | `Listed`; `Refused.n` |
| `Subscribe` | none | none | `Subscribed`, then `Changed` |
| `Send` | `TurnStart` | none | `Sent`; `Down` where its harness is down |
| `Interrupt` | `TurnInterrupt` | none | `Interrupted`; `Down` where its harness is down |
| `Meter` | `RateLimitsRead`, to the Server configured now | none | `Metered` |
| `Redeem` | `ResetConsume`, to the Server configured now | none | `Redeemed` |

An input that names a session not kept answers `Unknown`, before any
emission. A refusal from Codex is `Refused.<its JSON-RPC error code>`; an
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
read again from the offset kept. A Follow that is `Unfollowed`, or
unobserved, ends the loop (reported on standard error), and a `List` that
finds the session Up sets it going again. An adopted session, Down, is
followed once from offset 0, its state read, and then rested (`State::down`).

A `HarnessReset` that waits is done by the loop that applies the event
bringing the session to Rested: it emits `ThreadUnload` and `ThreadResume`,
and the loop goes on.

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

| Emission | Codex's method | Parameters |
|---|---|---|
| `ThreadStart` | `thread/start` | `model` (the Latest's id), `cwd`, `config.model_reasoning_effort` (the model's effort word); answers `thread.id` |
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
app-server: the thread answers `reasoningEffort: xhigh`). The words are `low`,
`medium`, `high`, `xhigh`, `max`, `ultra`.

How a call ends: Codex answers, the emission's own outcome; Codex refuses with
a JSON-RPC error, `Un…` with its code and no other number (`Unredeemed.0` and
`Unfollowed.<errno>` are the two places where there is no code of Codex's);
the Server cannot be reached or does not take the upgrade, no outcome,
`Rejected.Unadmitted`; the connection breaks after the request was written,
or the answer cannot be read, no outcome, `Unanswered`.

`Follow` finds the rollout under the transcripts as
`YYYY/MM/DD/rollout-<timestamp>-<thread id>.jsonl`, waiting on the kernel
(inotify) for the file or its directories to be created; waits until it is
longer than the offset by a whole line; reads to the last newline; reads each
line into a row type of the translator's own, by `payload.type`:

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
only; a `Configure.Latest` replaces the Latest of its model and pushes the
new one.

## Not done

- `thread/start` carries no approval policy or sandbox: Codex's own
  configuration decides, and a thread that asks for an approval waits for one
  no connection of this Nexus answers (a request of the server's is dropped).
- No timeout bounds a request to Codex: a server that never answers holds the
  emission's thread until the connection breaks.
- A Follow that waits for a rollout that never comes holds a translator thread
  and the Nexus's loop until a row or the connection ends it.
