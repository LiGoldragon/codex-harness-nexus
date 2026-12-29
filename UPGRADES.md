# Upgrades

## 0.8.2 — Logos Zero 55

The declarations and their generator are named Logos. The generated
Rust public API, greetings and 0.8 store format are unchanged from
0.8.1. No peer needs to move for the rename itself; for a cut from 0.7,
use the coordinated upgrade and sealed-copy rollback procedure below.

## 0.8.1 — the Codex Harness pair on Flow 1.10.5

Build and switch the Nexus, translator, public, meta and hook clients as
one set. The ordinary and meta greetings change; a new client must not
be paired with the running 0.7.0 service or with the staged 0.8.0
service. Match the library and both contracts to Flow 1.10.5
(`af54f9b`). Ordinary contract 0.9.0 removed its public source-text
`ETHOS` constant and stopped deriving the `Contracted` digest from that
text. `Input` still implements `Contracted` by projecting the generated
namespace `DIGEST`. The `FlowId` in identity, watch and fold records
remains a string newtype. The 0.8 store format and its 0.7 migration,
translator packages, and package entry points are unchanged.

For a future cut, keep an untouched copy of the **closed** 0.7 store
for rollback. `HookName` changes from an arbitrary word to four choices:
SessionStart, PermissionRequest, PostToolUse and PostCompact. Before
opening a working copy, use 0.7 to remove saved names outside that list.
The new launcher exits nonzero on an unsupported saved name and logs
the refused name. A refused open can already change the working store
bytes and create the place-lock file, leaving translator socket entries.
Roll back from the untouched closed copy, not the attempted store.
Keep the five pair settings together
(FlowsRoot, IdentityProducer, SessionsDirectories, ThreadDatabases and
SubscriberCapacity). Supply Place separately as the launch argument.
Write the Datom values in the required spelling:
a word that can stand bare must stand bare. Proof of a new pair on
copied stores is not an instruction to switch either running service.

## 0.8.0 — for the Flow turnover

Deploy the ordinary and meta clients, Nexus and translator together with the new
Flow. They share its `FlowId`; both Codex Harness greetings change. Harness
events and state use the names in their shared types, and rollout payloads keep
their positions. A string that can stand bare is refused in guillemets.
Update CriomOS-home's `codex-harness-nexus.nix` with this pin: write the pair's
Place, FlowsRoot, IdentityProducer, SessionsDirectories and ThreadDatabases in
the required spelling, and replace the `codex-harness-pair-070` unit with the
new release's unit.

On open, the hooks family changes from text names to the four typed hook names.
Its other fields, the sessions and the saved subscriber capacity remain. The
four already named hook settings are unchanged in meaning. A kept hook name
outside the four prevents the new store from opening; remove it using 0.7.0
first. The live store has no such names. Keep the closed old store before open
so the previous generation can be restored with its bytes.

The launcher now exits successfully on SIGTERM. A kill from elsewhere no
longer triggers `Restart=on-failure`.

## 0.7.0

The Nexus installs Codex's hooks itself (guuc 253, p1j5). This is a subversion: the store gains a family.

**The settings.** meta-signal-codex-harness-nexus 0.7.0 adds five hook settings to Configure:
- `Hooks`, the hook names (`SessionStart`, `PermissionRequest`, `PostToolUse`, `PostCompact`);
- `RemoveHook`;
- `HookClient`, the absolute path of `codex-harness-hook`;
- `CodexHomes`, the Codex homes to install into, each a `CODEX_HOME`;
- `CodexExecutable`, the absolute path of `codex`.

They are kept in a new family, `codex_harness_hooks_v1`, with one record per Codex home that may hold ours, and how each home was last installed. A home's record, `InstalledHome`, names the client last merged into it and the `TrustKeys` whose trust we wrote and have not cleared; a `TrustKey` is Codex's key for a hook, `<home>/hooks.json:<event>:<group>:<handler>`. The configuration's family is untouched, and a store from 0.6 opens as it is, with no hook set.

**When the hooks are installed.** Once the client, the homes and the executable are set, every Configure of a hook setting sends the translator an `Install` emission, carrying the recorded homes. The homes it reaches are the wanted homes, then the recorded homes not among them. For each home the translator:
1. lists the hooks through Codex's app server (session 1);
2. merges ours into the home's `hooks.json`, written whole and moved into place;
3. lists them again (session 2), clears the trust that is owed, and records the trust of ours with `config/batchWrite`.

Ours are the command entries whose command is the hook client, the one wanted now or the one the home last recorded. The owed trust keys are the home's recorded keys, and the keys session 1 lists for commands of ours: they are cleared in session 2 unless a hook is listed under them now.

**The merge.**
- In a wanted event, the first group of ours keeps its place and runs the client, or a group of ours is appended.
- Elsewhere ours are taken out. A group of ours that other groups follow is left empty in place, so no other entry's key, and so no other entry's trust, moves.
- Within a group, no other handler moves to a lower place. If taking ours out would do it, that is ours before another handler, or a duplicate of ours before one, the merge is refused: the file is not written, and the home is `Unmerged`, with a diagnostic that names the event and the group. The home's record stays as it was.
- A key owed that is not ours now and that no listed hook holds is cleared from `hooks.state`, one `replace` of `null` a key. A key another hook holds is never touched.
- Every other entry and its trust are left as they were, Herdr's among them.

**What is recorded.** The record after a home is the client and the keys of ours as Codex lists them now. It is dropped when the home is no longer wanted and no key is left. When trust could not be recorded, the record keeps the keys owed and the keys of ours now, so that the next Install finishes the cleaning, even when the home is no longer wanted. A home that is `Unmerged` keeps its record unchanged, and so does every home when the emission goes unobserved. A home that merged is recorded even when another did not, so dropping it from `CodexHomes` still takes ours out of it.

**What is reported.** Each home's outcome is kept and shown in the meta readout and its subscription, as `Installations`:
- `Installed`;
- `Untrusted`, when the merge is kept but the trust could not be recorded, or when Codex lists no hook of ours for a wanted event: Codex drops a hook name it does not know, or knows in another case, without a word, so the diagnostic names the hook names unlisted. A wanted name counts as listed only when Codex lists one of ours whose event, its first letter raised, is that name exactly, so `sessionStart` beside `SessionStart` is reported unlisted. The trust of the hooks that are listed is still recorded;
- `Unmerged`, when the file could not be read or written, when a handler of another would move, or when the emission went unobserved.

**What it depends on in Codex.** The hook trust of rust-v0.129.0 and later: a user hook runs only once `hooks.state."<key>".trusted_hash` in the home's `config.toml` equals its hash. The mechanism also needs `codex app-server` speaking JSON-RPC over its standard input and output (`initialize`, then `hooks/list` with `key`, `eventName`, `sourcePath`, `command` and `currentHash`), and `config/batchWrite`, where a null `replace` removes a key. The hash is Codex's own and does not depend on a hook's place in its event; the translator never computes it.

**The pins.** translator-serving 0.9.6 and translator-client 0.7.2, from translator 86999b7, and nexus, nexus-exchange and nexus-serving from nexus aaf1949 (nexus-serving 0.10.1). The translator now reopens sockets a dead process left behind, so a restarted pair binds both paths again without manual cleanup; a socket still accepting connections is left in place. The shared translator crate stays at 834a40c (translator 0.11.0), the one revision translator-serving and translator-client themselves name, so the build holds one translator.

The emission's shape changed, so the daemon and the translator of a pair must both be 0.7.0.

## 0.6.5

A session whose start names no rollout has its rollout looked up in Codex's own thread databases (guuc 236, p1j5). The `FindRollout` emission now carries the configured `ThreadDatabases` with the session's id. The translator opens each database for reading only, in the order they are set, and asks it `SELECT rollout_path FROM threads WHERE id = ?1`. The first database that holds the thread names the rollout, and the Nexus watches it. When no database holds the thread, or none can be read, the session is Unfound, and it waits for its rollout to appear in a sessions directory, as before. The translator links SQLite through rusqlite 0.37, built bundled. Because the emission's shape changed, the daemon and the translator of a pair must both be 0.6.5. The wire of the public and meta contracts and the store are unchanged.

## 0.6.4

The hook client `codex-harness-hook` comes with the translator (p1j5). Codex runs it at a hook with the hook's JSON on its standard input. It reads the payload as the typed `Report.Hook`: `SessionStart` with the thread's id and the rollout path when one is named, `PermissionRequest`, `PostToolUse`, and `PostCompact` with its trigger. It sends the report on the translator's public text lane, as `codex-harness` would, and finds its place as the other CLIs do, from `codex-harness.datom`. It prints nothing and always exits 0, so a hook of ours never stops Codex: a payload it cannot read, an event it does not know or an absent translator sends nothing. The `cli` package installs it beside `codex-harness` and `codex-harness-meta`. Nothing installs it as a Codex hook yet. The wire, the contracts and the store are unchanged.

## 0.6.3

Every caller's report is admitted (osh7, which withdraws e1am). A caller that reaches the public socket directly is answered as the paired translator is, and its subscription is carried. signal-codex-harness-nexus 0.8.0 no longer has `UnboundPeer`; this version pins it, and the store is unchanged.

The 0.6.2 notes are corrected:

- No report authority belongs to the paired translator. A Nexus keeps nobody out and checks only what it needs to run.
- Both sockets, meta and public, admit any peer that can open them. That is how a Nexus serves, not a boundary waiting on a ruling. Who can open them is the host's business: its users, its kernel, and the 0700 place directory the sockets are bound in.
- The translator mend, which would have taken emissions from the paired Nexus alone (gws4), does not land.

This version is not deployed until the text-budget ruling xw0p is built.

## 0.6.2

The Codex Harness Nexus moves onto ethos-zero 36 and the train: Flow 58d9a7a, harness-nexus-library 0.3.1, signal-codex-harness-nexus 0.7.0 and meta-signal-codex-harness-nexus 0.6.0.

operation.ethos is a Library and memory.ethos a Matrix. They generate the same names, and the store is unchanged: the tests open a 0.6.1 store and read it back the same.

The lane failure is renamed Unobserved.

The text budget is kept and answered by the Nexus: a valid one is stored and shown in the configuration readout, and an invalid one is refused as before. It bounds no parsing until the ruling xw0p is built.

Report authority is unchanged: only the paired translator reports. A direct caller on the public socket is refused as before, and is now told why: it is answered `ReportRefused(UnboundPeer)`, from signal-codex-harness-nexus 0.7.0, where 0.6.1 dropped its connection unanswered.

The meta socket is the train's: it now admits any peer able to open it, where before only the paired translator was admitted. This stays until the ruling xw0p is built. The socket file itself is not owner-only: codex-harness-meta.sock is created at 0755 under the usual umask, and only its place directory, at 0700, keeps other users out.

A boundary, not mended here: the shared translator's public socket admits any peer able to open it, and an emission names the executable the translator runs (gws4). The mend, which takes emissions from the paired Nexus alone, lands with translator d827. Until then this version is not deployed.
