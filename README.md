# codex-harness-nexus

The Codex Harness Nexus 1.0.0: the Nexus that keeps the sessions of a Codex
app-server, their state read from their rollouts, and the translator that is
the only part to speak to Codex's socket and to read its transcripts. Drawn
whole from Notion codex-harness-nexus 1.1.0; nothing of the earlier version
is kept.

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
codex-harness-meta 'Configure.Latest.Astra.gpt-6.4-astra'
Configured.Latest.Astra.gpt-6.4-astra
```

## The workspace

| Crate | What it holds |
|---|---|
| `crates/contract` | `codex-harness-contract` (lib `codex_harness`): the public `signal`, the `meta` signal, the `matrix` and the `emission`, each generated whole from its Ethos; under `codex`, every Codex and rollout word: the WebSocket framing, the lasting connection, the rollout follower and the `Emittable` of each emission |
| `crates/wire` | the Nexus's name and sockets, and the Matrix and the file it is kept in |
| `crates/daemon` | `codex-harness-nexus`: the Matrix behind a mutex, answered over the two sockets, a loop per session that is up, every effect an emission |
| `crates/translator` | `CodexHarnessTranslator` and the bins `codex-harness`, `codex-harness-meta`, `codex-harness-translator`, `codex-harness-pair`, `codex-harness-place` and `codex-harness-configuration` |
| (dependencies) | `harness`: harness-nexus-library 1.0.0; `capsule`, `loom` and `message`: the Capsule's contract and its stand-ins, path dependencies until the Capsule's 1.1.0 is pushed |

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
     [ Fable.claude-fable-5-2 Opus.claude-opus-5-5 Sonnet.claude-sonnet-5-5
       Haiku.claude-haiku-5-5 Astra.gpt-6.3-astra Sol.gpt-6.2-sol
       Luna.gpt-6-luna Terra.gpt-6.1-terra ] }'
codex-harness-pair '{ main <runtime> <state> }' codex-harness-nexus codex-harness-translator 70000 8388608 25 1048576 64
```

The first two fields are the Codex socket the sessions are started on and the
transcripts directory their rollouts are under; the list holds the `Latest` of
every model: the Nexus does not start with a model lacking its own.

## Proof

`cargo test --workspace --all-features` runs the tests against a fake
app-server, a fake emitter and rollout files; no live Codex.
`proof/live-codex.sh <bin-dir>` is the live proof, on an app-server of its own
(`codex app-server --listen unix://<temporary>`, a Codex home of its own, no
login): it starts a thread, lists, sends, interrupts, resets, stops, resumes
and ends it, and shows what a Subscribe saw. The Nix build needs the
Capsule's crates in git, not as path dependencies outside this repository.
