# Upgrades

## 1.3.0 — the repin of 82n3: Ethos Zero 52.0.1, Signal 18, Nexus 0.18, Translator sub-crates `ff0629a` (root 0.14.0 `6c878ba`), Capsule 1.3.1

**Move all peers together; a 1.2.8 peer does not greet.** The greeting is now
the `Input`'s digest composed with the `Output`'s (`<Input as Greeting>::GREETING`);
the per-file `DIGEST` constants are gone. Each socket's greeting moves
(checked by printing `<codex_harness::signal::Input as Greeting>::GREETING` and
`<codex_harness::meta::Input as Greeting>::GREETING` of this build), and a
1.2.8 peer's is refused with the new digest:

| Greeting | 1.2.8 | 1.3.0 |
|---|---|---|
| public socket | `8241496181835172281` | `310933609081210913` |
| meta socket | `-9000598215315280011` | `-7711053364229943004` |

**The Matrix file is read as it is.** Nothing in the Matrix's shape moves
(`Configuration.{ Server Transcripts Latests Milliseconds }`, `Sessions`, `Kept`
and `Resets` are the same archive, and so are the Capsule's `Latests` and
`Model` it holds), so a file of 1.2.8 reads and no upgrade is written, and no
subversion is cut for the file; a file of an earlier format is refused as
before (ruling csz3: no upgrade). The Matrix's own digest,
`<codex_harness::matrix::Configuration as Contracted>::CONTRACT_DIGEST`
(`-8339553434683042459`), is new at this Ethos Zero; the file does not carry
it. The repin moves the wire and the greetings, so every member takes a minor
version (1.3.0).

- **ethos-zero 52.0.1 (E, `ffd49c2`)**, the flake input (now named by
  revision, locked to it) and the generated-contract check. All four
  generated files are regenerated at E: every type bears `Contracted`, each
  `Input` bears `Greeting`, the `Configuration` bears a digest, and the
  emission's ten request structs are named `ThreadStart`, `ThreadUnload`,
  `ThreadResume`, `ThreadArchive`, `LoadedList`, `TurnStart`, `TurnInterrupt`,
  `RateLimitsRead`, `ResetConsume` and `Follow` (they were `…_Data`); the
  daemon and the translator's emitters follow. The outcomes keep their
  `_Data` names. No hand-written type is named by a declaration, and no hand-written
  `impl Contracted` stood, so none is added or removed.
- **signal 18.0.0 (S, `1ba7c85`)**, nexus 0.18.0, nexus-exchange and
  nexus-querying 0.12.0, nexus-serving 0.13.0 (N, `b066d9d`), translator
  sub-crates together at `ff0629a` (in place of T's `e4daca9`, after
  Direction's wjf4 and oorq): translator-client 0.10.0, translator-contract 0.7.0,
  translator-serving 0.15.2; tokio 1.54.2.
- **The translator root is held at `6c878ba` (0.14.0), the revision the
  sub-crates and the nexus crates name**; its source is the same at `6c878ba`,
  `e4daca9`, `a889e54` and `ff0629a`. A root at another revision gives two translators in
  the graph, and a consumer cannot patch the root to another revision.
- **harness-nexus-library 1.1.0 (`66a018e`)**, in place of 1.0.2 (`1baa0d9`),
  and **signal-message-nexus `865d0e4`** (`message` 0.2.0, `loom` 1.3.0), in
  place of message-nexus `78a777c`, which no crate is taken from any more.
- **Capsule Nexus 1.3.1.** `capsule-contract` 1.3.1 brings `Latests` and
  `Model`, unchanged in shape, with their digests, at `f779ba5`.
- datom-codec `f95ddde` and protos `e1d7e96` stay; the lock holds one of each,
  one signal (18.0.0) and one translator.

## 1.2.8 — a revision: one revision of the Capsule's contract, `message` and `loom`

**Nothing moves together on the wire.** No type, input or output changes: the
contracts, their digests and the Matrix file's format are 1.2.7's, and a 1.2.7
peer and a 1.2.8 peer speak the same wire. Every member is 1.2.8. The tests
follow in codex-harness-nexus-tests 0.3.6.

| Greeting | 1.2.7 | 1.2.8 |
|---|---|---|
| public socket | `8241496181835172281` | `8241496181835172281` (unchanged) |
| meta socket | `-9000598215315280011` | `-9000598215315280011` (unchanged) |

- **One revision of each in the lock.** The Capsule's contract is repinned from
  capsule-nexus `e2edf14` (1.2.4) to `e536d5d` (Capsule 1.2.5), and `message`
  and `loom` from message-nexus `2192306` to `78a777c`; `Cargo.lock` holds a
  single `capsule-contract`, a single `message` and a single `loom`. Cargo.nix
  and crate-hashes.json are regenerated.
- **Pins.** capsule-nexus `e536d5d`, message-nexus `78a777c` (`loom` and
  `message`); unchanged: harness-nexus-library `1baa0d9`, signal `f8483cd`,
  nexus `7708f8f`, translator `ec49803` and `1c5c8f1`, datom-codec `f95ddde`,
  protos `e1d7e96`.

## 1.2.7 — a revision: a socket reached but slow stays as it was; a Server time above zero

**Nothing moves together on the wire.** No type, input or output changes, on
harness-nexus 1.6.0: the contracts, their digests and the Matrix file's format
are 1.2.6's, and a 1.2.6 peer and a 1.2.7 peer speak the same wire. A Matrix
file whose Server time is zero or less, which 1.2.6 kept, is refused by 1.2.7
at the start, as one whose Follow time is. Every member is 1.2.7. The tests
follow in codex-harness-nexus-tests.

| Greeting | 1.2.6 | 1.2.7 |
|---|---|---|
| public socket | `8241496181835172281` | `8241496181835172281` (unchanged) |
| meta socket | `-9000598215315280011` | `-9000598215315280011` (unchanged) |

- **Only a failed connect is `Unadmitted`.** `Connection::opened` made every
  failure `Rejected.Unadmitted`: a failed, refused or late upgrade, a deadline
  spent between its steps, a late or refused `initialize`. `call` and
  `notify` did the same for a broken connection or a deadline spent before
  writing, so page 2 of `thread/loaded/list` that found no time was
  `Unadmitted`. The daemon read each as "nothing loaded", and its sessions went
  Down. Now `Unadmitted` comes from the connect itself failing (or begun with
  no time left) alone, where nothing was done; every failure after the socket
  is reached is `Unanswered`, and a refused `initialize` is Codex's own
  refusal with its code (`Unlisted` at a list). The daemon is unchanged in
  what it does with each outcome: a socket whose connect fails is Down, one
  reached that refuses or gives no answer in time, at the handshake or at any
  page, leaves its sessions as they were. Its doc comments (lib.rs, the
  translator module's) state it.
- **A Server time of zero or less is not kept.** `Configure.Server` with one
  is reported, answered `Unconfigured`, and keeps what was kept; the Matrix
  file refuses one on `read` and on `create` (`TimeNotKept`, which replaces
  `FollowTimeNotKept` and names the time), so the configuration tool refuses
  to write such a file and a first configuration with one does not start the
  Nexus; the tool no longer writes one and reports it.
- **The rule is written once for both times.** `codex_harness::KeptTime`
  (`Milliseconds`, kept above zero; it was `FollowTime`), `Time` (which time),
  and `Timed` (the first time of a `Configuration` or a `Set` that is not
  kept): the Configure, the Matrix file and so the tool and the start all use
  it.
- **Pins.** unchanged: capsule-nexus `e2edf14`, message-nexus `2192306`,
  harness-nexus-library `1baa0d9`, signal `f8483cd`, nexus `7708f8f`,
  translator `ec49803` and `1c5c8f1`, datom-codec `f95ddde`, protos `e1d7e96`.

## 1.2.6 — a revision: no staging name written in code

**Nothing moves together on the wire.** No type, input or output changes:
the contracts, their digests and the Matrix file's format are 1.2.5's, and a
1.2.5 peer and a 1.2.6 peer speak the same wire; a Matrix file 1.2.5 wrote is
read as it is. Every member is 1.2.6. The tests are
codex-harness-nexus-tests 0.3.3.

| Greeting | 1.2.5 | 1.2.6 |
|---|---|---|
| public socket | `8241496181835172281` | `8241496181835172281` (unchanged) |
| meta socket | `-9000598215315280011` | `-9000598215315280011` (unchanged) |

- **The Matrix file is staged under a name the library makes.** The Nexus's
  `write` staged in `<file>.next`, a literal in code, and the configuration
  tool in `<file>.<its process id>`. Both now archive the Matrix in a file of
  its own in the Matrix file's directory, made by `tempfile::NamedTempFile`
  (a name no one else has), and the Nexus's `write` persists it over the file
  (rename), the tool's `create` persists it with `persist_noclobber` (a file
  there is `Present`). As the Claude Harness Nexus does. A file left by an
  earlier version as `<file>.next` is no longer used, and is not removed.
- **New dependency.** `tempfile` 3 in `codex-harness-nexus-wire`; Cargo.lock
  and Cargo.nix regenerated.
- **Pins.** unchanged: capsule-nexus `e2edf14`, message-nexus `2192306`,
  harness-nexus-library `1baa0d9`, signal `f8483cd`, nexus `7708f8f`,
  translator `ec49803` and `1c5c8f1`, datom-codec `f95ddde`, protos `e1d7e96`.

## 1.2.5 — a revision: the real Message and Loom library of message-nexus, the Capsule at 1.2.4

**What moves together.** The public socket's contract imports the Message
and the Loom's `ThreadName` from message-nexus 0.1.0 and the Capsule's
`signal` from capsule-nexus 1.2.4, so the digest of the public and of the
meta contract change, and a 1.2.4 peer is refused by a 1.2.5 one: a client
repins to the same message-nexus (`2192306`), and a `Send` carries a
`Letter`. The Matrix file's format does not move (the generated `matrix.rs`
is the same as 1.2.4's); a file 1.2.4 wrote is read as it is. Every member is
1.2.5. The tests are codex-harness-nexus-tests 0.3.2.

| Greeting | 1.2.4 | 1.2.5 |
|---|---|---|
| public socket | `2931359523892457800` | `8241496181835172281` |
| meta socket | `4752401567656786409` | `-9000598215315280011` |

- **Message.** The `Message` a `Send` carries is the real one:
  `Message.[ Order.Letter Question.Letter Verbatim.Letter Paraphrased.Letter
  Notice.Letter Result.Letter ]`, `Letter.{ Sender RequestId String }`
  (message-nexus `crates/message/ethos/signal.ethos`). It was a bare string
  in each variant. The translator writes the Message as its datom into the
  turn's one text item, as before, so the text of a turn now holds the
  Letter: `Notice.{ { Capsule Somatic.Code } r1 «The fix is landed.» }`.
  The Nexus reads nothing inside a Message.
- **No code moves.** `signal.ethos` and `emission.ethos` already imported
  `:message:signal:[ Message ]` and `:loom:[ ThreadName ]`; regenerated with
  Ethos Zero 41 (`ab7a180`, the flake's input) the four generated files are
  byte-for-byte what 1.2.4 held (the flake's generated checks pass).
- **One of each crate in the lock.** `capsule`, from capsule-nexus, no
  longer brings `loom` and `message` stand-ins; `loom` 1.2.0 and `message`
  0.1.0 are message-nexus's.
- **Pins.** capsule-nexus `e2edf14` (Capsule 1.2.4, branch notion-capsule);
  message-nexus `2192306` (`loom` and `message`); harness-nexus-library
  `1baa0d9`, signal `f8483cd`, nexus `7708f8f`, translator `ec49803` and
  `1c5c8f1`, datom-codec `f95ddde`, protos `e1d7e96`: unchanged.

## 1.2.4 — a revision, from Notion codex-harness-nexus 1.7.0 and harness-nexus 1.5.0: a row writes no file, each session's turn, only an unreachable socket puts its sessions Down

**Nothing moves together on the wire.** No type, input or output changes:
the contracts, their digests and the Matrix file's format are 1.2.3's, and a
1.2.3 peer and a 1.2.4 peer speak the same wire; a Matrix file 1.2.3 wrote is
read as it is (its rows after the offset it holds are read again at the
start). Every member is 1.2.4.

| Greeting | 1.2.3 | 1.2.4 |
|---|---|---|
| public socket | `2931359523892457800` | `2931359523892457800` (unchanged) |
| meta socket | `4752401567656786409` | `4752401567656786409` (unchanged) |

- **The Follow time, set long** (harness-nexus 1.5.0, "What the Follow time
  bounds"). Growth was already answered at once and a rollout once found is
  not searched for again, so nothing in the Follow changes: the time bounds
  only how long a Follow outlasts a session let go. The emission lane waits
  without an idle bound for a Follow's answer, so a long Follow time is
  carried whole. The examples (README, the configuration tool, the tests'
  by-hand datoms) set it to 600000, as the Notion does.
- **A row writes no file** (harness-nexus 1.5.0, "The Matrix file,
  written"). `Matrix::changed_beyond_offsets` is
  `Matrix::changed_beyond_rows`: the file is written whole only where a
  session joins or leaves, its harness goes up or down, its socket or
  directory moves, a reset is kept or done, or a Configure is made. A row's
  state, tokens, work in flight and offset, and the Working a `Sent` makes,
  move the Matrix in memory alone. At the start each session's rows after
  the offset written are read again: one Up is followed on from it, and one
  Down is followed once, as an adopted one is, then rested.
- **Each session's turn** (harness-nexus 1.5.0, "A reset, and what crosses
  it"). `Stop`, `Resume`, `HarnessReset`, `End`, `Send`, `Interrupt` and a
  reset kept that comes due take the session's turn (`Turns`, one lock for
  each session, taken before the Matrix's, never while it is held), so a
  Stop or an End that crosses a reset holds (Down, or kept no more, once
  both are done) and a Send goes to the harness brought up. A reset kept
  is done, once due, only where it is still in `Resets`, the session kept,
  Up and resting; a reset done leaves `Resets`.
- **Working from Sent** (codex-harness-nexus 1.7.0's table). A `Sent` moves
  the session as `State::after` moves it on `PromptSubmitted`, published at
  once, before the rollout tells it, so a reset kept waits out the turn the
  Send began.
- **Only an unreachable socket puts its sessions Down**
  (codex-harness-nexus 1.7.0, "A socket, asked which sessions are loaded";
  harness-nexus 1.5.0, "A List, where one does not answer"). At the start
  and at each `List`, a socket that cannot be reached
  (`Unobserved.Rejected.Unadmitted`) loads nothing, so its sessions are
  Down; one that refuses or gives no answer in time, or whose list goes
  otherwise unobserved, leaves its sessions as they were. Each session Up
  and not followed is followed. `Listed` tells every session kept.
- **A connection whose call outlasts its time is kept.** 1.2.3 (audit N10)
  shut and reopened it, which makes Codex unload every thread the
  connection held and their Follows read Down: one slow answer, a long
  `thread/read` among them, put every session on the socket Down. That is
  what "refused, or no answer in time: its sessions stay as they were" and
  "only one that cannot be reached puts them Down" forbid, so the call is
  `Unanswered`, its waiter forgotten, and the connection stays with its
  threads; its late answer is dropped. A connection a request could not be
  written whole on is still recycled: a part of a frame breaks the
  connection's framing, and Codex has already lost it.
- **Unobserved reads Down** (codex-harness-nexus 1.7.0, "A Follow, and its
  time"). A Follow that ends with no outcome in any way (`Unanswered`,
  `Unsubmitted`, `Rejected`), not only `Unanswered`, puts its session Down,
  until a List finds it loaded.
- **A Follow that ends on its own is followed again** (harness-nexus 1.5.0).
  A Follow that ends `Unfollowed` leaves its session followed no more, its
  harness up, until the next `List`, `Resume`, `HarnessReset` or
  `Configure.Transcripts`: a `HarnessReset` of a session Up follows it where
  no loop does, kept or done at once (1.2.3 did so only after a reset done),
  and a `Configure.Transcripts` follows again each session Up that no loop
  follows.
- **An immediate reset that cannot bring the harness up is `Refused`**
  (harness-nexus 1.5.0, codex-harness-nexus 1.7.0's table): 1.2.3 answered
  so already (`Refused` with Codex's code, the session Down and published);
  where no outcome came it is `Unobserved`, as any input with no outcome is.
- The tests are codex-harness-nexus-tests 0.3.1 (branch `notion-harness`),
  with a scenario for each change.
- The pins are unchanged: harness-nexus-library `1baa0d9`, capsule-nexus
  `7710542` (Capsule 1.2.3), signal `f8483cd`, nexus `7708f8f`, translator
  `ec49803` and `1c5c8f1`, datom-codec `f95ddde`, protos `e1d7e96`.

## 1.2.3 — a revision, on the audit of the tranche 2 fixes (6nbp): N5, N9, N10, N11, N12, N13

**Nothing moves together on the wire.** No type, input or output changes:
the contracts, their digests and the Matrix file's format are 1.2.2's, and a
1.2.2 peer and a 1.2.3 peer speak the same wire; a Matrix file 1.2.2 wrote is
read as it is. Every member is 1.2.3.

| Greeting | 1.2.2 | 1.2.3 |
|---|---|---|
| public socket | `2931359523892457800` | `2931359523892457800` (unchanged) |
| meta socket | `4752401567656786409` | `4752401567656786409` (unchanged) |

- **N5, one writer.** `MatrixFile::create` (the configuration tool's) finds
  first whether anything is at the path, `Present`, before it writes
  anything; it stages its archive in a file of its own,
  `<file>.<its process id>`, made new, never the Nexus's `<file>.next`, then
  hard-links it to the path (still `Present` where a file came there
  meanwhile) and removes its own. A tool run against a running Nexus
  truncates, renames or removes nothing of the Nexus's.
- **N12, every Failed.** A subscriber's mailbox keeps each session's newest
  `Changed` alone, as before, and every `Failed`, in the turn it came: a
  newer failure replaces none. The dropped reset of Codex 8 (a reset due
  whose model has no Latest) publishes no `Changed`: nothing of the session
  changed, and the Notion has no other output that tells it; it leaves
  `Resets`, which is kept, and is reported on standard error.
- **N9 and N10, the Server's time.** One emission has one time, the
  Server's Milliseconds from its beginning (`codex::Deadline`,
  `connection::Calls`): the connect (by the socket's send timeout, which a
  Unix socket's connect waits by when the backlog is full), the upgrade,
  the `initialize`, every request's write and every answer's wait share it,
  so the pages of a `LoadedList` and the read and interrupt of a
  `TurnInterrupt` take no longer together than it. None is begun once it is
  spent (`Unadmitted`). A Server time of zero or less is therefore no time:
  every emission to it is `Unadmitted` at once. The Notion draws no
  refusal of it at `Configure` (only of a Follow time), so it is kept, and
  reported on standard error by the Nexus and by the configuration tool. A
  call whose answer outlasts the time, or whose request cannot be written
  whole, recycles its connection: it is shut and opened anew by the next
  emission, and Codex unloads the threads it held, which their Follows tell
  the Nexus. The `contract` crate's `rustix` gains its `net` feature, for
  the bounded connect.
- **N13.** `framing::receive` holds no more of a message than its bound,
  `signal::MAXIMUM_SIGNAL_BYTES`, whatever length a frame states: a longer
  message is read and dropped, `Received::Oversized`, and reported. An
  outcome of `account/rateLimitResetCredit/consume` not known here is
  reported and is `Unanswered`, not `Unredeemable` (Codex's four are read by
  name). What the translator keeps of a thread, the pipe of the connection
  that holds it and its remembered rollout, is let go when Codex unloads or
  archives it (`rollout::forget`). A `HarnessReset` whose resume is done
  emits the session's Follow where no loop follows it.
- **N11, literals and surface.** Every word of Codex's interface is written
  once, in the translator: each request's params are typed structs
  serialized by serde (`threadId` once, in `OnThread`), the JSON-RPC
  envelope too; the name the translator gives itself is one constant,
  `connection::CLIENT` (`clientInfo.name`, the upgrade's host, the head of
  each idempotency key). `DEPTH`, with how a rollout's name begins and ends,
  is Codex's own layout of its rollouts, an interface word written once in
  `rollout`. The inotify buffer is gone: each wait has a descriptor made
  anew, and what woke the last is dropped with it. The surface kept for
  tests alone leaves the crates: `Codex::matrix`, `Codex::observed`,
  `Codex::sessions_followed`, `framing::server_frame`,
  `framing::server_text` and `rollout::remembered_rollout`. A fake
  app-server's framing is the tests repository's.
- Not done, and named in DESIGN.md: the Matrix file's name and the `.next`
  suffix stay (moving to nexus-exchange's `<name>.memory` moves every
  deployed file); `TurnInterrupt`'s `thread/read` of a thread longer than a
  signal is dropped and unanswered.
- The tests are codex-harness-nexus-tests 0.3.1 (branch `notion-harness`),
  with a scenario for each fix.
- The pins are unchanged: harness-nexus-library `1baa0d9`, capsule-nexus
  `7710542` (Capsule 1.2.3), signal `f8483cd`, nexus `7708f8f`, translator
  `ec49803` and `1c5c8f1`, datom-codec `f95ddde`, protos `e1d7e96`.

## 1.2.2 — a revision, from Notion codex-harness-nexus 1.6.0 and harness-nexus 1.4.0: the Follow time above zero, the sessions listed at the start, a rollout under any day

**Nothing moves together on the wire.** No type, input or output changes:
the contracts, their digests and the Matrix file's format are 1.2.1's, and a
1.2.1 peer and a 1.2.2 peer speak the same wire. Every member is 1.2.2. One
Matrix file 1.2.1 read is refused: one whose Follow time is zero or less
(1.2.1 kept such a `Configure.FollowTime`). The Nexus does not start from it;
take it away and write a new one with `codex-harness-configuration`, its
Follow time above zero, and adopt again (`Adopt`) the sessions it kept.

| Greeting | 1.2.1 | 1.2.2 |
|---|---|---|
| public socket | `2931359523892457800` | `2931359523892457800` (unchanged) |
| meta socket | `4752401567656786409` | `4752401567656786409` (unchanged) |

- **The Follow time, above zero** (harness-nexus 1.4.0, codex-harness-nexus
  1.6.0). A Follow time of zero or less is not kept, by one rule
  (`codex_harness::FollowTime`, in the contract crate): `Configure.FollowTime`
  of zero or less is reported and answered `Unconfigured`, and nothing
  changes; `MatrixFile::create` refuses a Matrix that has one and writes
  nothing (`MatrixFileError::FollowTimeNotKept`), so the configuration tool
  refuses it; and `MatrixFile::read` refuses one, so the Nexus does not start.
- **The sessions listed at the start** (codex-harness-nexus 1.6.0, "At its
  start"). `Codex::begin`, before either socket is accepted on, emits
  `LoadedList` to each socket a session is kept on: a session is Up only
  where Codex lists it loaded, and a socket that gives no list leaves its
  sessions Down; each session Up is followed from the offset kept. The
  translator is started beside the Nexus and may not listen yet, so at the
  start a `LoadedList` no translator took (`Unsubmitted`, nothing done) is
  emitted again after the admission's retry delay, until one takes it. A
  `List` shares the listing (`servers_kept`, `loaded`, `listed`) and is
  answered as before.
- **A rollout under any day** (codex-harness-nexus 1.6.0, "The rollout,
  under any day"). A Follow whose rollout is not found yet watches the
  transcripts and every year, month and day under them, the newest and the
  older, not the newest alone: a rollout created under any day, or a day
  created under any month, is seen while the Follow waits.
- DESIGN.md's "Not done" loses the three lines these close; it names the
  subscriber's mailbox of harness-nexus 1.4.0 (the nexus library's, of nexus
  1.6.0), which is not built here.
- The tests are codex-harness-nexus-tests 0.3.1 (branch `notion-harness`).
- The pins are unchanged: harness-nexus-library `1baa0d9`, capsule-nexus
  `7710542` (Capsule 1.2.3), signal `f8483cd`, nexus `7708f8f`, translator
  `ec49803` and `1c5c8f1`, datom-codec `f95ddde`, protos `e1d7e96`.

## 1.2.1 — a revision: the tests move to codex-harness-nexus-tests

**Nothing moves together.** No contract, no file format and no behaviour
changes: the Matrix file of 1.2.0 is read as it is, and a 1.2.0 peer and a
1.2.1 peer speak the same wire. Every member is 1.2.1. Audit A4, vision
testing: a repository's tests live in a repository of their own, apart from
the code they test.

| Greeting | 1.2.0 | 1.2.1 |
|---|---|---|
| public socket | `2931359523892457800` | `2931359523892457800` (unchanged) |
| meta socket | `4752401567656786409` | `4752401567656786409` (unchanged) |

- **The tests move.** Every `#[cfg(test)]` module (the daemon's, the wire's,
  the Matrix file's, the framing's and the rollout's),
  `crates/contract/tests/`, `crates/translator/tests/` and
  `proof/live-codex.sh` are removed, and are in codex-harness-nexus-tests
  (branch `notion-harness`, 0.3.0), which takes these crates by git at a
  pinned commit and runs every one of them, 96 tests, each scenario on the
  filesystem in a sandbox of its own. The dev-dependencies of the contract,
  the daemon, the translator and the wire go with them, and the contract's
  `[[test]]` table.
- **What the tests need, exposed.** Readings of the crates' anatomy, which
  the tests read inside the crates before: `Codex::sessions_followed()`,
  every session a loop follows now; the framing's opcodes and bits, `TEXT`,
  `CONTINUATION`, `CLOSE`, `PING`, `PONG`, `FINAL` and `MASKED`, public
  beside `client_frame` and `server_frame`, which take an opcode; and
  `rollout::remembered_rollout(transcripts, session)`, the rollout
  remembered for a session.
- **The gate.** `checks.default` keeps `cargo fmt`, each member built with
  every feature and linted by clippy over every target, its documentation
  and the generated contracts; the member checks are the base's own check on
  every feature, which runs no test.
- The pins are unchanged: harness-nexus-library `1baa0d9`, capsule-nexus
  `7710542` (Capsule 1.2.3), signal `f8483cd`, nexus `7708f8f`, translator
  `ec49803` and `1c5c8f1`, datom-codec `f95ddde`, protos `e1d7e96`.

## 1.2.0 — from Notion codex-harness-nexus 1.5.0 and harness-nexus 1.3.0: the Follow time, the Server's time, the Capsule's Latests, Unconfigured, Unredeemable, Failed, a subscriber given the newest

**Move everything together: the pair, every peer that greets either socket,
and the place's Matrix file.** The public signal, the meta signal, the
Matrix and the emission all change, so every member is 1.2.0 and a 1.1 peer
is refused with the new digest. There is no upgrade of the Matrix file: a
file of an earlier format (1.1 or 1.0) is refused when the Nexus opens it,
the Nexus does not start, and the file is left as it is. Take it away and
give the place a new one with `codex-harness-configuration`, both times set
there:

```sh
codex-harness-configuration "$state/codex-harness-matrix.signal" \
  '{ { /run/user/1000/codex.sock 60000 } /home/li/.codex/sessions [ … ] 60000 }'
```

The sessions a 1.1 file kept are not carried over; adopt them again
(`Adopt`) where they are wanted.

| Greeting | 1.1.1 | 1.2.0 |
|---|---|---|
| public socket | `-120552559755207485` | `2931359523892457800` |
| meta socket | `-5926893663082162325` | `4752401567656786409` |

- **The Follow time** (audit A2, Codex 2). `Follow.{ Transcripts SessionId
  Offset Milliseconds }`, and `Following` gains `Quiet`. The translator waits
  for the rollout to grow, finding it included, for the Follow's time at
  most, polling its inotify watch and the connection's pipe with the time
  left: growth answers `Followed` at once, the time passing answers `Quiet`.
  On `Quiet` nothing changes and no offset is kept; the Nexus emits the next
  Follow only while the session is kept and its harness is up, and otherwise
  its loop ends, so no Follow, and no thread of the Nexus or the translator,
  waits longer than its time on a session that was stopped, ended, or
  adopted with no rollout. Meta `Configure.FollowTime.<milliseconds>`; the
  Matrix keeps it in its Configuration.
- **The Server's time** (Codex 5). `Server.{ Socket Milliseconds }`,
  `Socket.String`: `Configure.Server.{ /run/codex.sock 60000 }`. A call to
  Codex waits for its answer that long at most and is then
  `Unobserved.Unanswered`; each write, and the opening of a connection
  (`Rejected.Unadmitted` where it does not end in time), are bounded by it.
  No lock is held while a connection opens, so one hung app-server holds
  back no emission to another. A kept session stays on the socket it was
  started on (`Kept.{ Observed Socket Directory Offset ⟦ WorkId ⟧ }`), called
  within the time configured now; `List` asks each socket.
- **The Matrix as the Notion draws it.** `Configuration.{ Server Transcripts
  Latests Milliseconds }`, `Latests` the Capsule's; the id a model is started
  with is found by the Capsule's `Latests::model_id_of_model_variant` and set
  by `with_latest_replacing_model_variant` (audit D9): this repository's own
  lookup, `Matrix::model_id` and `Matrix::with_latest`, is gone.
  `Resets.⟦ SessionId ⟧` as before; the Signal's `Resets.Integer` is now
  `Credits` (D5).
- **Codex asks nothing** (Codex 4, D2). `thread/start` and `thread/resume`
  carry `approvalPolicy: never`, and every request Codex still makes on a
  connection, an approval among them, is declined at once with a JSON-RPC
  error under its own id (Codex reads that, for an approval, as denied), so
  no turn waits on an answer no one gives.
- **Unconfigured.** A `Configure` writes the file first: where it cannot be
  written it is reported, answered `Unconfigured`, and nothing changes. Only
  the Nexus writes over its Matrix file: `codex-harness-configuration` writes
  one only where there is none, with every value (the Server's time and the
  Follow time among them), and otherwise refuses and writes nothing; it no
  longer replaces the configuration of a file that is there.
- **HarnessReset of a session whose harness is down** answers `Reset` at
  once: nothing is done and no Latest is looked up (D7). One whose harness is
  up, of a model with no Latest, is still `Unlaunchable`.
- **The quota.** `Quota.{ ⟦ Window ⟧ Credits }`, `Credits.Integer`. A
  `Redeem` with nothing to redeem (Codex's `noCredit`, `nothingToReset`, or
  any outcome other than `reset` and `alreadyRedeemed`) answers the new bare
  output `Unredeemable` (the emission's `Redeeming` gains it, D4);
  `Unredeemed(0)` is gone.
- **Failed** (D3). A rollout row `task_complete` carrying `payload.error` is
  `Event::Failed` with the text of `error.message`, and is the turn's end
  (the library moves the state as for `TurnEnded`). The Nexus tells
  subscribers `Failed.{ SessionId Failure }` beside the `Changed`.
- **What a subscriber is told** (D8). `Subscribed` once, then `Changed` and
  `Failed`. Each subscriber has a mailbox of its own that keeps the newest
  `Changed` and the newest `Failed` of each session it has not yet taken, so
  one that has not taken a session's last `Changed` is given that session's
  newest alone: nothing queues, no `Lagged` is made, and no number bounds it.
  `SUBSCRIBER_CAPACITY` and the nexus library's `Publisher` are no longer
  used; this is written in this repository (`Subscribers`, `Mailbox`), with
  no change to nexus-serving, whose `Reply::Subscribed` takes any stream.
- **No upgrade.** `matrix_file::legacy` and its trial decode, the 1.0-to-1.1
  upgrade, are gone, and `MatrixFile::open` with them: the Nexus starts from
  `MatrixFile::read`. The nexus library at `7708f8f` offers no signal file
  that begins with the digest of the type it holds, so the file carries no
  such mark, and an earlier format is told by its failing to restore (tested
  with archives of the 1.1 layout).
- **Ethos.** Regenerated with Ethos Zero 41 (`ab7a180`), the four files the
  Notion's, with the one change kept from 1.0.0: `LoadedList`,
  `RateLimitsRead` and `ResetConsume` carry `.{ Server }`, since the
  generator still refuses the Notion's `.Server` (`Collision.Server`, D1).
- **Pins**, unchanged: harness-nexus-library 1.0.2 (`1baa0d9`);
  `capsule-contract`, `loom` and `message` at capsule-nexus `7710542`; nexus
  `7708f8f`, signal `f8483cd`, translator `1c5c8f1` (client, serving,
  contract) and `ec49803` (shared translator), datom-codec `f95ddde`, protos
  `e1d7e96`. The daemon now depends on `futures-util` and no longer on
  `nexus`.
- **Not in this release.** The tests stay in this repository (Codex 12). The
  translator still issues `thread/read` before `turn/interrupt` (D10).

## 1.1.1 — a revision on the tranche 2 audit: strict transitions, broken connections, resets under one lock, the Matrix written on change

**Move the pair and every peer that greets it together; the Matrix file is
read as it is.** The Matrix's format is unchanged (no type in it moved, and a
1.1.0 file reads as before, with no upgrade), so this is a revision. This
repository's Ethos is unchanged, but each greeting covers the Capsule's
contract it imports, which moved at Capsule 1.2.1 (`Latests` was added to its
signal), so a 1.1.0 peer is refused with the new digest:

| Greeting | 1.1.0 | 1.1.1 |
|---|---|---|
| public socket | `-4451012171367833990` | `-120552559755207485` |
| meta socket | `-8982021780739134497` | `-5926893663082162325` |

Every member is 1.1.1.

- **Pins** (audit A1, Codex 1): harness-nexus-library 1.0.2 at `1baa0d9`
  (from 1.0.0 at `27361f3`), whose `State::after` follows the diagram of
  harness-nexus 1.3.0 strictly: an Ended session takes no event, Dry and
  Rested take no TurnEnded or PermissionAsked, and a turn that ends while
  Blocked ends as one that ends while Working. Its `State::down`, which the
  Nexus already used, rests a session whose harness goes down.
  `capsule-contract`, `loom` and `message` 1.2.3 at capsule-nexus `7710542`
  (from 1.2.0 at `8209436`), which pins the same library and the translator
  libraries at `1c5c8f1`, as here. One of each is in the lock. The effort's
  word and the key Codex reads it under are now the Capsule's
  (`Model::effort_word`, `capsule::effort::CODEX_EFFORT_CONFIGURATION_KEY`),
  no longer a second copy here.
- **A broken connection to Codex takes its sessions Down** (Codex 6). The
  translator keeps, for each thread a connection started or resumed, the read
  end of a pipe whose write end the connection drops when it breaks; the
  Follow of that thread polls it beside its inotify watch and, when it hangs
  up, ends with no outcome. The Nexus, reading a Follow of its current loop
  that went unanswered, marks the session Down (its state rested), keeps the
  Matrix and publishes the `Changed` at once, with no List; a `Send` or an
  `Interrupt` then answers `Down`. A translator that is gone is read the same
  way.
- **A Server that cannot be listed lists nothing** (Codex 3). `List` no
  longer answers `Refused` when one Server refuses or cannot be reached: that
  Server is reported on standard error, its sessions are Down (each change
  published), and the others are answered as before.
- **Resets** (Codex 8, 9, 10). `HarnessReset` reads the session's presence
  and state and either acts at once or pushes onto `Resets` under one hold of
  the Matrix, so a Follow that lands between cannot leave it waiting a turn
  more; it answers `Reset` when the reset is done or kept. A reset due whose
  model has no Latest by then is dropped from `Resets`, reported on standard
  error, and the session's `Changed` published. A reset, at once or due,
  whose unload is done and whose resume fails or goes unobserved leaves the
  session Down, kept and published by its `Changed` (at once, it answers the
  resume's `Refused.n` or `Unobserved`).
- **The Matrix written on change** (A3, Codex 7). The file is written only
  where the Matrix tells more than the file beyond the offsets (state,
  tokens, presence, work in flight, Server, directory, the sessions, the
  resets, the configuration). A Follow that moved only the offset costs no
  write; its offset is written with the next change of anything else. A
  Nexus that stops between reads those rows again from the offset written;
  they changed nothing the first time and change nothing again.
- **A rollout found once** (Codex 11). The translator remembers, for its
  life, each session's rollout path once found (by the transcripts and the
  session), and every later Follow of the session watches that file alone,
  with no walk of the transcripts. While it is not found, the Follow watches
  only the transcripts and their newest year, month and day, and finds it
  one way, by walking for the name that ends in the thread's id. A
  remembered rollout that can no longer be read is forgotten.
- **Not in this revision.** A Follow of a session taken down by `Stop` or
  `End`, or of an adopted id whose rollout never comes, still waits until its
  rollout grows or its connection breaks (audit A2, Codex 2): 1.2.0 gives
  each Follow a time. The tests stay in this repository.
- **Tests.** A Server that cannot be listed beside one that can; a Follow
  that goes unanswered taking its session Down, published and kept; a reset
  at once and a kept reset whose resume fails; a reset due whose model has no
  Latest; rows that move only the offset; the Matrix's comparison beyond the
  offsets; a Follow ended by its connection's breaking, whether the rollout
  exists or not, and what the rollout holds told all the same; a rollout
  remembered once found; a Follow of a thread whose fake app-server closed
  the connection.

## 1.1.0 — from Notion codex-harness-nexus 1.2.0

**Move the peers together; the Matrix file is upgraded on open.** The public
and the meta signal change (each greets with a new digest, below), the Matrix
file changes, and every member is 1.1.0.

- **`Latest` is the Capsule's `{ Model ModelId }`** (capsule-nexus 1.5.0,
  Capsule 1.2.0, `82094365`), in place of eight variants paired with the
  eight of `Model`. The Nexus keeps one Latest for a variant of `Model` at
  most and looks it up by the variant alone, the effort never read;
  `Configure.Latest` replaces the Latest of its variant whatever effort it is
  written at. Example: `Configure.Latest.{ Astra.Medium gpt-6.4-astra }`
  (the old `Configure.Latest.Astra.gpt-6.4-astra` is no longer read). The id
  read into `ThreadStart` and `ThreadResume` is the Latest of the session's
  variant. `codex-harness-configuration` takes Latests in the new form, and
  no longer needs one for every model.
- **`Unlaunchable`, a new bare output.** `Start`, `Resume` and `HarnessReset`
  of a model with no Latest answer `Unlaunchable` and make no emission (a
  `HarnessReset` is refused so also where the session is Down or would only
  wait). The Nexus used to start only from a Matrix with a Latest for every
  model, and `read_complete`, `missing` and `Incomplete` are gone: it starts
  from the file it finds.
- **The Matrix file is upgraded on open.** A 1.0.0 file is read in its own
  types (kept, read only, as `matrix_file::legacy`); each old Latest of a
  variant becomes `{ that variant at its lowest effort (Low), its id }`, its
  sessions and its resets are kept, and the file is written again whole in the
  new format before the Nexus answers anything. A file holding no Latest is
  upgraded all the same. The old and the new are told apart by trial (the new
  is tried first), not by a marker; do not hand-write an old-format file to a
  1.1 Nexus. A 1.0.0 Nexus cannot read a file a 1.1.0 Nexus has written.
- **Greetings.** The public socket greets with `-4451012171367833990` and the
  meta socket with `-8982021780739134497`. The 1.0.0 greetings
  (`-6707535786565385645`, `-7117194733203370606`) are refused with the new
  digest.
- **Pins.** capsule-contract, loom and message 1.2.0 at capsule-nexus
  `82094365` (were `91de1dc`, 1.1.0); translator-client 0.9.0,
  translator-contract 0.6.0 and translator-serving 0.14.0 at translator
  `1c5c8f1` (were `d59fb48`), the pins that Capsule uses; shared-translator
  stays at `ec49803`. One of each is in the lock. The generated contract is
  Ethos Zero 41 (`ab7a180`) as before; only `signal.rs` changes.

## 1.0.0 — a new version line: the rewrite from Notion codex-harness-nexus 1.1.0

**A new Nexus, not an upgrade of the one before it.** It is built from the
vision alone and keeps nothing of the earlier implementation: its crates, its
hook, its stores, its sockets and its configuration are all new. Move nothing
across; start it with `codex-harness-configuration` and `codex-harness-pair`.

- **Members**: `codex-harness-contract` (lib `codex_harness`),
  `codex-harness-nexus-wire`, `codex-harness-nexus` (the Nexus) and
  `codex-harness-nexus-translator`, each 1.0.0.
- **Contracts**: Notion's four Ethos blocks (signal, meta, matrix, emission),
  generated together with Ethos Zero 41 (`ab7a180`). One change: `LoadedList`,
  `RateLimitsRead` and `ResetConsume` carry `.{ Server }` instead of
  `.Server`, which the generator refuses to bind three times.
- **Imports**: harness-nexus-library 1.0.0 (`27361f3`); the Capsule's
  `Model`, `Directory`, `Latest` and `ModelId`, its `loom` and its `message`,
  as path dependencies until its 1.1.0 is pushed (then git dependencies on
  capsule-nexus, branch notion-capsule).
- **The envelope**: the bare signal, with the identity `Enveloping`; no
  `Call.{ Caller … }`, no `Failed` string.
- **The Matrix is kept**: one signal file in the state directory, rewritten
  whole before each answer that changed it. A session outlives a restart.
- **Following**: a loop per session that is up, one Follow outstanding, each
  event applied with `State::after`; a subscription is a stream of
  `Subscribed` and `Changed`. `Failed` is declared and produced by nothing.
- **Pins**: nexus `7708f8f`, signal `f8483cd`, translator `d59fb48`
  (contract, serving, client) and `ec49803` (shared translator), datom-codec
  `f95ddde`, protos `e1d7e96`.
