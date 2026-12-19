# codex-harness-nexus

The Codex Harness Nexus 1.1.1: the Nexus that keeps the sessions of a Codex
app-server, their state read from their rollouts, and the translator that is
the only part to speak to Codex's socket and to read its transcripts. From
Notion codex-harness-nexus 1.2.0, which follows the Capsule's Latest as
capsule-nexus 1.5.0 declares it (1.0.0 was drawn whole from 1.1.0 of the
Notion; see UPGRADES.md).

## By hand

```sh
codex-harness 'Start.{
  { Capsule Somatic.Code }
  Astra.Medium
  /home/li/primary }'
Started.019b2f6e-8c41-7d2a-9e55-3f0a6c1d4b72
codex-harness 'Send.{ 019b2f6e-8c41-7d2a-9e55-3f0a6c1d4b72 Notice.«The fix is landed.» }'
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
  2 }
codex-harness Redeem
Redeemed
codex-harness Subscribe
Subscribed.[ … ]
Changed.{ … }
```

```sh
codex-harness-meta 'Configure.Server./example/run/codex.sock'
Configured.Server./example/run/codex.sock
codex-harness-meta 'Configure.Transcripts./example/codex/sessions'
Configured.Transcripts./example/codex/sessions
codex-harness-meta 'Configure.Latest.{ Astra.Medium gpt-6.4-astra }'
Configured.Latest.{ Astra.Medium gpt-6.4-astra }
```

A Latest is a model and its id. It is kept by the model's variant alone: one
for Astra, whatever effort it is written at, and `Configure.Latest` replaces
it. The id a `Start`, a `Resume` or a `HarnessReset` launches with is the
Latest of the session's model variant. A model with none is `Unlaunchable`
(`Start`, `Resume` and `HarnessReset` answer so, and emit nothing):

```sh
codex-harness 'Start.{ { Capsule Somatic.Code } Luna.Low /home/li/primary }'
Unlaunchable
```

## The workspace

| Crate | What it holds |
|---|---|
| `crates/contract` | `codex-harness-contract` (lib `codex_harness`): the public `signal`, the `meta` signal, the `matrix` and the `emission`, each generated whole from its Ethos; under `codex`, every Codex and rollout word: the WebSocket framing, the lasting connection, the rollout follower and the `Emittable` of each emission |
| `crates/wire` | the Nexus's name and sockets, and the Matrix and the file it is kept in |
| `crates/daemon` | `codex-harness-nexus`: the Matrix behind a mutex, answered over the two sockets, a loop per session that is up, every effect an emission |
| `crates/translator` | `CodexHarnessTranslator` and the bins `codex-harness`, `codex-harness-meta`, `codex-harness-translator`, `codex-harness-pair`, `codex-harness-place` and `codex-harness-configuration` |
| (dependencies) | `harness`: harness-nexus-library 1.0.2 (`1baa0d9`); `capsule`, `loom` and `message`: the Capsule's contract and its stand-ins, git dependencies on capsule-nexus 1.2.3 (`7710542`, branch notion-capsule) |

The Nexus makes no string and works on none, and holds no serde, no JSON, no
socket to Codex and no rollout: it links the contract without `codex`.

## Starting it

The Nexus does not start without its Matrix: an archive of
`codex_harness::matrix` in `codex-harness-matrix.signal`, in the place's state
directory. Write its configuration with the translator's tool, then start the
pair:

```sh
codex-harness-configuration "$state/codex-harness-matrix.signal" \
  '{ /run/user/1000/codex.sock /home/li/.codex/sessions
     [ { Fable.Low claude-fable-5-2 } { Opus.Low claude-opus-5-5 }
       { Sonnet.Low claude-sonnet-5-5 } { Haiku.Low claude-haiku-5-5 }
       { Astra.Low gpt-6.3-astra } { Sol.Low gpt-6.2-sol }
       { Luna.Low gpt-6-luna } { Terra.Low gpt-6.1-terra } ] }'
codex-harness-pair '{ main <runtime> <state> }' codex-harness-nexus codex-harness-translator 70000 8388608 25 1048576 64
```

The first two fields are the Codex socket the sessions are started on and the
transcripts directory their rollouts are under; the list holds the Latests, a
model at any one of its efforts and its id, one for a variant at most (the last
written stands). The Nexus starts with the Latests it holds: a model with none
is not launched, `Unlaunchable`. A Matrix file the 1.0.0 Nexus wrote is
upgraded when the Nexus opens it.

## Proof

`cargo test --workspace --all-features` runs the tests against a fake
app-server, a fake emitter and rollout files; no live Codex.
`proof/live-codex.sh <bin-dir>` is the live proof, on an app-server of its own
(`codex app-server --listen unix://<temporary>`, a Codex home of its own, no
login, or only a copy of an `auth.json` given in `CODEX_LOGIN_FROM`): it
starts a thread, lists, sends, interrupts, resets, stops, resumes and ends it,
shows that a Start of a model with no Latest is `Unlaunchable`, and shows what
a Subscribe saw.
