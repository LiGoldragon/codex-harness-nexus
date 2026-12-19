# Upgrades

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
