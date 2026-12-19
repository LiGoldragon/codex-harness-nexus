# Upgrades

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
