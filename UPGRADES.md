# Upgrades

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
