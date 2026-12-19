# codex-harness-nexus

The Codex Harness Nexus 1.3.0: the Nexus that keeps the sessions of a Codex
app-server, their state read from their rollouts, and the translator that is
the only part to speak to Codex's socket and to read its transcripts. From
Notion codex-harness-nexus 1.7.0 and harness-nexus 1.6.0, on the Capsule's
contract as capsule-nexus 1.6.0 declares it (1.0.0 was drawn whole from 1.1.0
of the Notion; see UPGRADES.md).

## By hand

```sh
codex-harness 'Start.{
  { Capsule Somatic.Code }
  Astra.Medium
  /home/li/primary }'
Started.019b2f6e-8c41-7d2a-9e55-3f0a6c1d4b72
codex-harness 'Send.{ 019b2f6e-8c41-7d2a-9e55-3f0a6c1d4b72
  Notice.{ { Capsule Somatic.Code } r1 «The fix is landed.» } }'
Sent
codex-harness List
Listed.[
  { 019b2f6e-8c41-7d2a-9e55-3f0a6c1d4b72
    { Capsule Somatic.Code }
    Astra.Medium
    Flowing.Working
    48210
    Up }
  { 019a77d0-2e19-7c3b-8f04-51b9d6e2a3c8
    { Loom Somatic.Code }
    Sol.High
    Flowing.Rested
    131540
    Down } ]
codex-harness 'HarnessReset.019b2f6e-8c41-7d2a-9e55-3f0a6c1d4b72'
Reset
codex-harness 'Stop.019b2f6e-8c41-7d2a-9e55-3f0a6c1d4b72'
Stopped
codex-harness 'Resume.019b2f6e-8c41-7d2a-9e55-3f0a6c1d4b72'
Resumed
codex-harness Meter
Metered.{
  [ { 300 42 1797638400 }
    { 10080 81 1798156800 } ]
  1 }
codex-harness Redeem
Redeemed
codex-harness Redeem
Unredeemable
codex-harness Subscribe
Subscribed.[ … ]
Changed.{ … }
Failed.{ 019b2f6e-8c41-7d2a-9e55-3f0a6c1d4b72 «stream disconnected before completion» }
```

`Metered` tells each window (its length in minutes, the percent used, when it
resets) and the credits left to redeem. A `Redeem` with none to redeem is
`Unredeemable`. A subscriber is told `Subscribed` once, then `Changed` and
`Failed`; one that has not taken a session's last `Changed` is given that
session's newest alone.

```sh
codex-harness-meta 'Configure.Server.{ /example/run/codex.sock 60000 }'
Configured.Server.{ /example/run/codex.sock 60000 }
codex-harness-meta 'Configure.Transcripts./example/codex/sessions'
Configured.Transcripts./example/codex/sessions
codex-harness-meta 'Configure.Latest.{ Astra.Medium gpt-6.4-astra }'
Configured.Latest.{ Astra.Medium gpt-6.4-astra }
codex-harness-meta 'Configure.FollowTime.600000'
Configured.FollowTime.600000
codex-harness-meta 'Configure.FollowTime.0'
Unconfigured
```

A Server is the socket sessions are started on and how long an emission to
it may take, in milliseconds: every call the emission makes, the connect
among them, shares that one time, and a call that outlasts it is
`Unobserved.Unanswered`; its connection is kept, with every thread it holds.
A time of zero or
less is not kept, as a Follow time of zero or less is not: it is
`Unconfigured`, and what was kept stays. A session kept stays on the socket it
was started on; the time is the one configured now. The Follow time is how
long one Follow waits for a session's rollout to grow before it answers
Quiet. Growth is answered at once, whatever the time, so the time bounds only
how long a Follow outlasts a session let go, and it is set long. Only a time
above zero is kept, a Server time as a Follow time: one of zero or less
is `Unconfigured`. A Configure whose file cannot be
written is `Unconfigured` too, and nothing changes. A Follow whose rollout is
not written yet sees it created under any day's directory of the
transcripts, the newest or an older one.

Sessions are started and resumed so that Codex asks nothing of them (its
approval policy `never`), and any request Codex still makes, an approval
among them, is declined at once.

A Latest is a model and its id. It is kept by the model's variant alone: one
for Astra, whatever effort it is written at, and `Configure.Latest` replaces
it. The id a `Start`, a `Resume` or a `HarnessReset` launches with is the
Latest of the session's model variant, found by the Capsule's `Latests`. A
model with none is `Unlaunchable` (`Start`, `Resume` and the `HarnessReset`
of a session whose harness is up answer so, and emit nothing; a
`HarnessReset` of a session whose harness is down is `Reset` at once):

```sh
codex-harness 'Start.{ { Capsule Somatic.Code } Luna.Low /home/li/primary }'
Unlaunchable
```

## The workspace

| Crate | What it holds |
|---|---|
| `crates/contract` | `codex-harness-contract` (lib `codex_harness`): the public `signal`, the `meta` signal, the `matrix` and the `emission`, each generated whole from its Ethos; under `codex`, every Codex and rollout word: the WebSocket framing, the lasting connection, the rollout follower and the `Emittable` of each emission |
| `crates/wire` | the Nexus's name and sockets, and the Matrix and the file it is kept in |
| `crates/daemon` | `codex-harness-nexus`: the Matrix behind a mutex, answered over the two sockets, a loop per session that is up, every effect an emission, and each subscriber's mailbox: the newest change of each session, and every failure |
| `crates/translator` | `CodexHarnessTranslator` and the bins `codex-harness`, `codex-harness-meta`, `codex-harness-translator`, `codex-harness-pair`, `codex-harness-place` and `codex-harness-configuration` |
| (dependencies) | `harness`: harness-nexus-library 1.1.0 (`66a018e`); `capsule`: the Capsule's contract, a git dependency on capsule-nexus 1.3.1 (branch notion-capsule, `f779ba5`); `loom` 1.3.0 and `message` 0.2.0: the Loom's library and the message contract, git dependencies on signal-message-nexus (`865d0e4`) |

The Nexus makes no string and works on none, and holds no serde, no JSON, no
socket to Codex and no rollout: it links the contract without `codex`.

## Starting it

The Nexus does not start without its Matrix: an archive of
`codex_harness::matrix` in `codex-harness-matrix.signal`, in the place's state
directory. Write the first one with the translator's tool, then start the
pair:

```sh
codex-harness-configuration "$state/codex-harness-matrix.signal" \
  '{ { /run/user/1000/codex.sock 60000 } /home/li/.codex/sessions
     [ { Fable.Low claude-fable-5-2 } { Opus.Low claude-opus-5-5 }
       { Sonnet.Low claude-sonnet-5-5 } { Haiku.Low claude-haiku-5-5 }
       { Astra.Low gpt-6.3-astra } { Sol.Low gpt-6.2-sol }
       { Luna.Low gpt-6-luna } { Terra.Low gpt-6.1-terra } ]
     600000 }'
codex-harness-pair '{ main <runtime> <state> }' codex-harness-nexus codex-harness-translator 70000 8388608 25 1048576 64
```

The first field is the Server: the Codex socket the sessions are started on,
and how long a call to it may take, in milliseconds. Then the transcripts
directory their rollouts are under; the list of Latests, a model at any one of
its efforts and its id, one for a variant at most (the last written stands);
and the Follow time, how long a Follow waits for a rollout to grow, in
milliseconds, above zero. Both times, the Server's and the Follow time, are
kept only above zero: the tool refuses a file that holds one of zero or less
and writes nothing, and the Nexus does not start from a file that holds one.
Every value is given here; none is written in code. The Nexus starts with the
Latests it holds: a model with none is not launched, `Unlaunchable`.

Before it answers any input, the Nexus asks each socket a session is kept on
which sessions are loaded, as a List does: a session is Up where Codex lists
it loaded, Down where it does not; one on a socket that cannot be reached is
Down, where the connect itself fails; one on a socket that is reached and
refuses or answers late, its handshake or its list, is as it was. Then
each session's rows after the offset written are read again: a row of a
rollout writes no file, and the file is written whole only for what cannot
be read again (a session kept or not, its harness up or down, a reset kept or
done, a Configure).

The inputs on one session's harness are made one after another, so a Stop or
an End that crosses a reset holds and a Send goes to the harness brought up;
a session is Working from Sent, so a reset kept waits out that turn. A Follow
that ends with no outcome reads Down; one that ends `Unfollowed` is followed
again by the next List, Resume, HarnessReset or Configure.Transcripts.

The tool writes a Matrix file only where there is none; where one is there it
refuses before it writes anything, and every change after the first is a
Configure on meta: only the Nexus writes over its file. The tool stages its
bytes in a file of its own, named by the temporary-file library and never the Nexus's, so a tool run against a
running Nexus touches nothing of it. A Matrix file of an earlier format
is refused when the Nexus opens it, and the Nexus does not start: take the
old file away and write a new one with the tool, both times set there.

## Proof

The tests live apart, in
[codex-harness-nexus-tests](https://github.com/LiGoldragon/codex-harness-nexus-tests)
(branch `notion-harness`), which takes these crates by git at a pinned
commit: the Nexus against a scripted emitter, every emission against a fake
app-server, rollout files, the Matrix file and the package's configuration
tool, each scenario in a sandbox of its own; no live Codex. Its
`proof/live-codex.sh <bin-dir>` is the live proof, on an app-server of its own
(`codex app-server --listen unix://<temporary>`, a Codex home of its own, no
login, or only a copy of an `auth.json` given in `CODEX_LOGIN_FROM`): it
configures both times (`CODEX_CALL_MILLISECONDS`, `CODEX_FOLLOW_MILLISECONDS`),
shows that the configuration tool refuses a place that has its file, starts a
thread, lists, sends, interrupts, resets, stops it, resets it while it is down
(`Reset`), resumes and ends it, shows that a Start of a model with no Latest
is `Unlaunchable`, and shows what a Subscribe saw, `Subscribed` once.

This repository's `checks.default` is its gate: `cargo fmt`, each member
built with every feature and linted by clippy over every target
(`-D warnings`), its documentation built, and each generated contract
compared with what Ethos Zero generates.
