#!/usr/bin/env bash
# The live proof of the Codex Harness Nexus 1.0.0, on a Codex app-server of its own.
#
#   proof/live-codex.sh <bin-dir> [<directory>]
#
# <bin-dir> holds codex-harness, codex-harness-meta, codex-harness-configuration,
# codex-harness-pair, codex-harness-nexus and codex-harness-translator (for a
# cargo build, `target/debug`). <directory> is where the thread works (a
# temporary directory when not given).
#
# The app-server is started here, listening on a Unix socket of a temporary
# directory, with a Codex home of its own: it is not the user's daemon and
# shares nothing with it. With no login, no turn can be billed: a Start, a
# List, a Stop, a Resume, an End and a Subscribe are answered, a Send is
# taken and its turn fails, a Meter is refused. With CODEX_LOGIN_FROM naming
# a Codex home, its auth.json alone is copied into the private home (removed
# with it on exit), so the model answers and the quota is read; nothing of
# that home is changed.
# On exit, whatever happened, the pair and the app-server are stopped.
set -euo pipefail

bin=${1:?usage: live-codex.sh <bin-dir> [<directory>]}
base=$(mktemp -d)
directory=${2:-$base/work}
mkdir -p "$directory"

export XDG_RUNTIME_DIR=$base/run
export XDG_STATE_HOME=$base/state
export XDG_CONFIG_HOME=$base/config
mkdir -p "$XDG_RUNTIME_DIR" "$XDG_STATE_HOME" "$XDG_CONFIG_HOME/nexus"
export CODEX_HOME=$base/codex-home
mkdir -p "$CODEX_HOME"
if [[ -n ${CODEX_LOGIN_FROM:-} ]]; then
  install -m 600 "$CODEX_LOGIN_FROM/auth.json" "$CODEX_HOME/auth.json"
fi

place_name=proof
runtime_place=$XDG_RUNTIME_DIR/nexus/$place_name
state_place=$XDG_STATE_HOME/nexus/$place_name
mkdir -p "$runtime_place" "$state_place"
printf '{ %s }\n' "$place_name" >"$XDG_CONFIG_HOME/nexus/codex-harness.datom"

server_pid=
pair_pid=
subscribe_pid=
cleanup() {
  status=$?
  set +e
  for pid in "$subscribe_pid" "$pair_pid" "$server_pid"; do
    [[ -z $pid ]] || { kill "$pid" 2>/dev/null; wait "$pid" 2>/dev/null; }
  done
  rm -rf "$base"
  exit "$status"
}
trap cleanup EXIT

say() { printf '%s\n' "$*"; }
ask() { # ask <command> <datom>: runs it, prints the datom and its answer, keeps the answer
  reply=$("$bin/$1" "$2")
  say "$1 '$2'"
  say "  $reply"
}

socket=$base/codex.sock
codex app-server --listen "unix://$socket" >"$base/server.log" 2>&1 &
server_pid=$!
for _ in $(seq 1 100); do
  [[ -S $socket ]] && break
  sleep .1
done
[[ -S $socket ]] || { cat "$base/server.log" >&2; exit 1; }

transcripts=$CODEX_HOME/sessions
"$bin/codex-harness-configuration" "$state_place/codex-harness-matrix.signal" \
  "{ $socket $transcripts [ Fable.claude-fable-5-2 Opus.claude-opus-5-5 Sonnet.claude-sonnet-5-5 Haiku.claude-haiku-5-5 Astra.gpt-5.5 Sol.gpt-5.5 Luna.gpt-5.5 Terra.gpt-5.5 ] }"
place="{ $place_name $runtime_place $state_place }"
"$bin/codex-harness-pair" "$place" "$bin/codex-harness-nexus" "$bin/codex-harness-translator" \
  70000 8388608 25 1048576 64 >"$base/pair.log" 2>&1 &
pair_pid=$!
for _ in $(seq 1 200); do
  [[ -S $runtime_place/codex-harness.sock && -S $runtime_place/codex-harness-translator.sock ]] && break
  kill -0 "$pair_pid" 2>/dev/null || { cat "$base/pair.log" >&2; exit 1; }
  sleep .05
done
[[ -S $runtime_place/codex-harness.sock ]] || { cat "$base/pair.log" >&2; exit 1; }

ask codex-harness-meta "Configure.Server.$socket"
ask codex-harness-meta "Configure.Transcripts.$transcripts"
ask codex-harness-meta "Configure.Latest.Astra.${CODEX_ASTRA_ID:-gpt-6.3-astra}"

"$bin/codex-harness" Subscribe >"$base/subscribe.log" 2>&1 &
subscribe_pid=$!

ask codex-harness "Start.{ { Proof Somatic.Code } Astra.Low $directory }"
[[ $reply == Started.* ]] || { echo "no thread started" >&2; cat "$base/pair.log" >&2; exit 1; }
session=${reply#Started.}
ask codex-harness List
[[ $reply == *"$session"* && $reply == *Up* ]] || { echo "the thread is not listed up" >&2; exit 1; }
ask codex-harness "Send.{ $session Notice.«The fix is landed. Answer with the one word: ready» }"
if [[ -n ${CODEX_LOGIN_FROM:-} ]]; then
  # Logged in, the turn runs: wait until Subscribe tells it rested.
  rested=
  for _ in $(seq 1 "${CODEX_TURN_SECONDS:-180}"); do
    grep -q 'Flowing.Rested' "$base/subscribe.log" && { rested=yes; break; }
    sleep 1
  done
  [[ -n $rested ]] || { echo "the turn did not end" >&2; cat "$base/subscribe.log" >&2; exit 1; }
  say "the turn ended: Subscribe told Flowing.Rested"
fi
ask codex-harness "Interrupt.$session"
ask codex-harness "HarnessReset.$session"
ask codex-harness "Stop.$session"
ask codex-harness "Send.{ $session Notice.«Still there?» }"
ask codex-harness "Resume.$session"
ask codex-harness List
ask codex-harness Meter
ask codex-harness "End.$session"
ask codex-harness List
sleep 1
say "Subscribe saw:"
sed 's/^/  /' "$base/subscribe.log"
