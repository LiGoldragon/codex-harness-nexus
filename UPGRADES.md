# Upgrades

## 0.7.0

The Nexus installs Codex's hooks itself (guuc 253, p1j5). This is a subversion: the store gains a family.

**The settings.** meta-signal-codex-harness-nexus 0.7.0 adds five hook settings to Configure:
- `Hooks`, the hook names (`SessionStart`, `PermissionRequest`, `PostToolUse`, `PostCompact`);
- `RemoveHook`;
- `HookClient`, the absolute path of `codex-harness-hook`;
- `CodexHomes`, the Codex homes to install into, each a `CODEX_HOME`;
- `CodexExecutable`, the absolute path of `codex`.

They are kept in a new family, `codex_harness_hooks_v1`, with what the last whole merge installed and how each home was last installed. The configuration's family is untouched, and a store from 0.6 opens as it is, with no hook set.

**When the hooks are installed.** Once the client, the homes and the executable are set, every Configure of a hook setting sends the translator an `Install` emission. For each home, wanted now or installed before, the translator:
1. lists the hooks through Codex's app server;
2. merges ours into the home's `hooks.json`, written whole and moved into place;
3. lists them again, and records the trust of ours with `config/batchWrite`.

Ours are the command entries whose command is the hook client, the one wanted now or the one last installed.

**The merge.**
- In a wanted event, the first group of ours keeps its place and runs the client, or a group of ours is appended.
- Elsewhere ours are taken out. A group of ours that other groups follow is left empty in place, so no other entry's key, and so no other entry's trust, moves.
- A place ours no longer holds loses its trust entry.
- Every other entry and its trust are left as they were, Herdr's among them.

**What is reported.** Each home's outcome is kept and shown in the meta readout and its subscription, as `Installations`:
- `Installed`;
- `Untrusted`, when the merge is kept but the trust could not be recorded;
- `Unmerged`, when the file could not be read or written, or the emission went unobserved.

**What it depends on in Codex.** The hook trust of rust-v0.129.0 and later: a user hook runs only once `hooks.state."<key>".trusted_hash` in the home's `config.toml` equals its hash. The mechanism also needs `codex app-server` speaking JSON-RPC over its standard input and output (`initialize`, then `hooks/list` with `key`, `sourcePath`, `command` and `currentHash`), and `config/batchWrite`, where a null value removes a key. The hash is Codex's own; the translator never computes it.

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
