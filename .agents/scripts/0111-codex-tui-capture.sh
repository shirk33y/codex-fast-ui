#!/usr/bin/env bash
#DESCRIPTION: Drive Codex TUI headlessly and record the terminal session with timing metadata.
#USAGE: .agents/scripts/0111-codex-tui-capture.sh [--backend agent-tty|script] [--timeout SEC] [--dry-run]

set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
MODEL="${CODEX_TUI_CAPTURE_MODEL:-gpt-5.4-mini}"
EFFORT="${CODEX_TUI_CAPTURE_EFFORT:-low}"
CODEX_BIN="${CODEX_TUI_CAPTURE_CODEX_BIN:-codex}"
BACKEND="${CODEX_TUI_CAPTURE_BACKEND:-agent-tty}"
TIMEOUT_SECONDS="${CODEX_TUI_CAPTURE_TIMEOUT_SECONDS:-900}"
COLS="${CODEX_TUI_CAPTURE_COLS:-120}"
ROWS="${CODEX_TUI_CAPTURE_ROWS:-36}"
SENTINEL="${CODEX_TUI_CAPTURE_SENTINEL:-CAPTURE_SMOKE_DONE}"
AGENT_TTY_VERSION="${CODEX_TUI_CAPTURE_AGENT_TTY_VERSION:-0.5.0}"
DRY_RUN=0
SELF_TEST=0
AGENT_TTY_HOME=""
AGENT_TTY_SESSION_ID=""
SCRIPT_SESSION_NAME=""
SCRIPT_RECORDER_PID=""
declare -a AGENT_TTY=()

usage() {
  sed -n '2,3p' "$0" | sed 's/^#//'
  cat <<EOF

Options:
  --backend agent-tty|script   Use agent-tty asciicast export or util-linux script+tmux.
  --timeout SEC                Max time to wait for the Codex response sentinel.
  --dry-run                    Print resolved command and artifact paths without running Codex.
  --self-test                  Use a local fake Codex TUI instead of calling the model.
  -h, --help                   Show this help.

Environment:
  CODEX_TUI_CAPTURE_MODEL      Default: $MODEL
  CODEX_TUI_CAPTURE_EFFORT     Default: $EFFORT
  CODEX_TUI_CAPTURE_BACKEND    Default: $BACKEND
  CODEX_TUI_CAPTURE_CODEX_BIN   Default: $CODEX_BIN
  CODEX_TUI_CAPTURE_PROMPT     Override the smoke-test prompt.
  CODEX_TUI_CAPTURE_WORKDIR    Default: repo root.
EOF
}

while [[ $# -gt 0 ]]; do
  case "$1" in
    --backend)
      BACKEND="${2:?missing backend}"
      shift 2
      ;;
    --timeout)
      TIMEOUT_SECONDS="${2:?missing timeout}"
      shift 2
      ;;
    --dry-run)
      DRY_RUN=1
      shift
      ;;
    --self-test)
      SELF_TEST=1
      shift
      ;;
    -h|--help)
      usage
      exit 0
      ;;
    *)
      echo "unknown arg: $1" >&2
      usage >&2
      exit 2
      ;;
  esac
done

if [[ "$BACKEND" != "agent-tty" && "$BACKEND" != "script" ]]; then
  echo "backend must be agent-tty or script, got: $BACKEND" >&2
  exit 2
fi

require_cmd() {
  local cmd="$1"
  if ! command -v "$cmd" >/dev/null 2>&1; then
    echo "missing required command: $cmd" >&2
    exit 127
  fi
}

next_agents_id() {
  local last
  last="$(
    for d in "$ROOT/.agents/scripts" "$ROOT/.agents/artifacts" "$ROOT/.agents/todos" "$ROOT/.agents/done" "$ROOT/.agents/plans"; do
      find "$d" -maxdepth 1 2>/dev/null
    done \
      | sed 's#.*/##' \
      | sed -nE 's/^([0-9]{4})-.*/\1/p' \
      | sort -n \
      | tail -1
  )"
  if [[ -z "$last" ]]; then
    printf '0001'
  else
    printf '%04d' "$((10#$last + 1))"
  fi
}

shell_quote_array() {
  local arg
  for arg in "$@"; do
    printf '%q ' "$arg"
  done
}

WORKDIR="${CODEX_TUI_CAPTURE_WORKDIR:-$ROOT}"
STAMP="$(date +%Y%m%d-%H%M%S)"
RUN_ID="$(next_agents_id)"
OUTDIR="${CODEX_TUI_CAPTURE_OUTDIR:-$ROOT/.agents/artifacts/${RUN_ID}-codex-tui-capture-${STAMP}}"
PROMPT_FILE="$OUTDIR/prompt.txt"
SUMMARY_FILE="$OUTDIR/summary.json"

set_artifact_paths() {
  PROMPT_FILE="$OUTDIR/prompt.txt"
  SUMMARY_FILE="$OUTDIR/summary.json"
}

reserve_outdir() {
  if [[ -n "${CODEX_TUI_CAPTURE_OUTDIR:-}" ]]; then
    mkdir -p "$OUTDIR"
    set_artifact_paths
    return
  fi

  local candidate
  while true; do
    RUN_ID="$(next_agents_id)"
    candidate="$ROOT/.agents/artifacts/${RUN_ID}-codex-tui-capture-${STAMP}"
    if mkdir "$candidate" 2>/dev/null; then
      OUTDIR="$candidate"
      set_artifact_paths
      return
    fi
    sleep 0.1
  done
}

sentinel_prompt_instruction() {
  if [[ "$SENTINEL" == *_* ]]; then
    local before_underscore="${SENTINEL%_*}"
    local after_underscore="${SENTINEL##*_}"
    printf 'Finish with exactly the token made by joining `%s`, `_`, and `%s` on its own line.' "$before_underscore" "$after_underscore"
  else
    local len="${#SENTINEL}"
    local mid=$((len / 2))
    printf 'Finish with exactly the token made by joining `%s` and `%s` on its own line.' "${SENTINEL:0:mid}" "${SENTINEL:mid}"
  fi
}

SENTINEL_PROMPT_INSTRUCTION="$(sentinel_prompt_instruction)"
PROMPT="${CODEX_TUI_CAPTURE_PROMPT:-"This is an automated Codex TUI capture smoke test. Please do all of the following, concisely, in one response: 1. Show a tiny Fibonacci implementation as a code block, but do not write files. 2. Run the shell command \`ls\` in the current directory and summarize three visible entries. 3. Write a short four-sentence article about why timestamped terminal captures help debug TUI apps. 4. ${SENTINEL_PROMPT_INSTRUCTION}"}"

CODEX_CMD=()

build_codex_cmd() {
  CODEX_CMD=(
    "$CODEX_BIN"
    --no-alt-screen
    -m "$MODEL"
    -c "model_reasoning_effort=\"$EFFORT\""
    -a never
    -s workspace-write
    -C "$WORKDIR"
  )
}

print_plan() {
  cat <<EOF
backend: $BACKEND
model: $MODEL
effort: $EFFORT
codex_bin: $CODEX_BIN
self_test: $SELF_TEST
workdir: $WORKDIR
timeout_seconds: $TIMEOUT_SECONDS
outdir: $OUTDIR
codex_command: $(shell_quote_array "${CODEX_CMD[@]}")
EOF
}

write_common_files() {
  mkdir -p "$OUTDIR"
  printf '%s\n' "$PROMPT" > "$PROMPT_FILE"
}

prepare_self_test_bin() {
  [[ "$SELF_TEST" == "1" ]] || return 0
  local fake_bin="$OUTDIR/fake-codex-tui.sh"
  if [[ "$DRY_RUN" == "1" ]]; then
    CODEX_BIN="$fake_bin"
    return 0
  fi
  mkdir -p "$OUTDIR"
  cat > "$fake_bin" <<'EOF'
#!/usr/bin/env bash
set -euo pipefail

sentinel="${CODEX_TUI_CAPTURE_SENTINEL:-CAPTURE_SMOKE_DONE}"
printf 'Fake Codex TUI ready\n'
printf 'Args:'
printf ' %q' "$@"
printf '\n'

while IFS= read -r line; do
  [[ -n "$line" ]] && break
done

cat <<FAKE_OUTPUT

Assistant:

\`\`\`python
def fibonacci(n: int) -> int:
    if n < 2:
        return n
    return fibonacci(n - 1) + fibonacci(n - 2)
\`\`\`

\$ ls
Cargo.toml
src
.agents

Timestamped terminal captures make TUI failures reproducible instead of anecdotal.
They preserve timing, redraws, prompts, and command output in one reviewable trace.
That makes regressions easier to compare across implementations.
For agents, the recording is proof that the workflow actually ran.

${sentinel}
FAKE_OUTPUT
sleep 5
EOF
  chmod +x "$fake_bin"
  CODEX_BIN="$fake_bin"
}

agent_tty_cmd() {
  if command -v agent-tty >/dev/null 2>&1; then
    printf '%s\n' "agent-tty"
    return
  fi
  if command -v npx >/dev/null 2>&1; then
    printf '%s\n' "npx -y agent-tty@$AGENT_TTY_VERSION"
    return
  fi
  echo "agent-tty is not installed and npx is unavailable" >&2
  exit 127
}

json_field() {
  local expr="$1"
  jq -r "$expr // empty"
}

run_agent_tty_backend() {
  require_cmd jq
  require_cmd "$CODEX_BIN"
  write_common_files

  local agent_tty_string
  local create_json
  local timeout_ms
  timeout_ms="$((TIMEOUT_SECONDS * 1000))"
  agent_tty_string="$(agent_tty_cmd)"
  read -r -a AGENT_TTY <<< "$agent_tty_string"
  AGENT_TTY_HOME="$OUTDIR/agent-tty-home"

  "${AGENT_TTY[@]}" --home "$AGENT_TTY_HOME" doctor --json > "$OUTDIR/agent-tty-doctor.json" 2>&1 || true
  create_json="$("${AGENT_TTY[@]}" --home "$AGENT_TTY_HOME" create --json --cwd "$WORKDIR" --cols "$COLS" --rows "$ROWS" --name "codex-tui-capture-$STAMP" -- "${CODEX_CMD[@]}")"
  printf '%s\n' "$create_json" > "$OUTDIR/agent-tty-create.json"
  AGENT_TTY_SESSION_ID="$(printf '%s\n' "$create_json" | json_field '.result.sessionId')"
  if [[ -z "$AGENT_TTY_SESSION_ID" ]]; then
    echo "agent-tty create did not return result.sessionId" >&2
    exit 1
  fi

  cleanup_agent_tty() {
    if [[ -n "${AGENT_TTY_SESSION_ID:-}" ]]; then
      "${AGENT_TTY[@]}" --home "$AGENT_TTY_HOME" destroy "$AGENT_TTY_SESSION_ID" --json > "$OUTDIR/agent-tty-destroy.json" 2>&1 || true
      AGENT_TTY_SESSION_ID=""
    fi
  }
  trap cleanup_agent_tty EXIT

  "${AGENT_TTY[@]}" --home "$AGENT_TTY_HOME" wait "$AGENT_TTY_SESSION_ID" --screen-stable-ms 1500 --timeout 30000 --json > "$OUTDIR/agent-tty-ready.json" || true
  "${AGENT_TTY[@]}" --home "$AGENT_TTY_HOME" paste "$AGENT_TTY_SESSION_ID" --file "$PROMPT_FILE" --json > "$OUTDIR/agent-tty-paste.json"
  "${AGENT_TTY[@]}" --home "$AGENT_TTY_HOME" send-keys "$AGENT_TTY_SESSION_ID" Enter --json > "$OUTDIR/agent-tty-enter.json"
  "${AGENT_TTY[@]}" --home "$AGENT_TTY_HOME" wait "$AGENT_TTY_SESSION_ID" --text "$SENTINEL" --timeout "$timeout_ms" --json > "$OUTDIR/agent-tty-wait-done.json"
  "${AGENT_TTY[@]}" --home "$AGENT_TTY_HOME" snapshot "$AGENT_TTY_SESSION_ID" --format text --json > "$OUTDIR/snapshot.json"
  "${AGENT_TTY[@]}" --home "$AGENT_TTY_HOME" record export "$AGENT_TTY_SESSION_ID" --format asciicast --out "$OUTDIR/codex-tui.cast" --json > "$OUTDIR/agent-tty-export-asciicast.json"
  "${AGENT_TTY[@]}" --home "$AGENT_TTY_HOME" record export "$AGENT_TTY_SESSION_ID" --format webm --out "$OUTDIR/codex-tui.webm" --timing accelerated --json > "$OUTDIR/agent-tty-export-webm.json" 2>&1 || true

  local webm_json
  webm_json=null
  if [[ -s "$OUTDIR/codex-tui.webm" ]]; then
    webm_json="\"$OUTDIR/codex-tui.webm\""
  fi

  cat > "$SUMMARY_FILE" <<EOF
{
  "backend": "agent-tty",
  "model": "$MODEL",
  "effort": "$EFFORT",
  "workdir": "$WORKDIR",
  "prompt": "$PROMPT_FILE",
  "asciicast": "$OUTDIR/codex-tui.cast",
  "webm": $webm_json,
  "snapshot": "$OUTDIR/snapshot.json",
  "sentinel": "$SENTINEL"
}
EOF
}

run_script_backend() {
  require_cmd "$CODEX_BIN"
  require_cmd tmux
  require_cmd script
  write_common_files

  local codex_shell
  local deadline
  local pane_text
  local found_sentinel
  SCRIPT_SESSION_NAME="codex-tui-capture-${STAMP}-${RUN_ID}"
  found_sentinel=0
  codex_shell="cd $(printf '%q' "$WORKDIR") && exec $(shell_quote_array "${CODEX_CMD[@]}")"

  cleanup_script_backend() {
    if [[ -n "${SCRIPT_SESSION_NAME:-}" ]]; then
      tmux kill-session -t "$SCRIPT_SESSION_NAME" >/dev/null 2>&1 || true
      SCRIPT_SESSION_NAME=""
    fi
    if [[ -n "${SCRIPT_RECORDER_PID:-}" ]]; then
      wait "$SCRIPT_RECORDER_PID" 2>/dev/null || true
      SCRIPT_RECORDER_PID=""
    fi
  }
  trap cleanup_script_backend EXIT

  tmux new-session -d -s "$SCRIPT_SESSION_NAME" -x "$COLS" -y "$ROWS" "$codex_shell"
  script -q -f -e -m advanced \
    -I "$OUTDIR/terminal.in" \
    -O "$OUTDIR/terminal.out" \
    -T "$OUTDIR/terminal.timing" \
    -c "TERM=xterm-256color tmux -u attach-session -t $(printf '%q' "$SCRIPT_SESSION_NAME")" &
  SCRIPT_RECORDER_PID="$!"

  sleep 3
  tmux load-buffer -b capture_prompt "$PROMPT_FILE"
  tmux paste-buffer -b capture_prompt -t "$SCRIPT_SESSION_NAME"
  tmux send-keys -t "$SCRIPT_SESSION_NAME" Enter

  deadline=$((SECONDS + TIMEOUT_SECONDS))
  while (( SECONDS < deadline )); do
    pane_text="$(tmux capture-pane -t "$SCRIPT_SESSION_NAME" -p -S -3000 2>/dev/null || true)"
    if grep -Fq "$SENTINEL" <<< "$pane_text"; then
      found_sentinel=1
      break
    fi
    sleep 1
  done

  if [[ "$found_sentinel" != "1" ]]; then
    pane_text="$(tmux capture-pane -t "$SCRIPT_SESSION_NAME" -p -S -3000 2>/dev/null || true)"
  fi
  printf '%s\n' "$pane_text" > "$OUTDIR/final-pane.txt"
  if ! grep -Fq "$SENTINEL" "$OUTDIR/final-pane.txt"; then
    echo "timed out waiting for sentinel: $SENTINEL" >&2
    exit 1
  fi

  tmux send-keys -t "$SCRIPT_SESSION_NAME" C-d >/dev/null 2>&1 || true
  sleep 2
  tmux detach-client -s "$SCRIPT_SESSION_NAME" >/dev/null 2>&1 || true
  tmux kill-session -t "$SCRIPT_SESSION_NAME" >/dev/null 2>&1 || true
  SCRIPT_SESSION_NAME=""
  wait "$SCRIPT_RECORDER_PID" || true
  SCRIPT_RECORDER_PID=""

  cat > "$OUTDIR/replay.sh" <<EOF
#!/usr/bin/env bash
set -euo pipefail
scriptreplay --log-timing "$(printf '%q' "$OUTDIR/terminal.timing")" --log-in "$(printf '%q' "$OUTDIR/terminal.in")" --log-out "$(printf '%q' "$OUTDIR/terminal.out")"
EOF
  chmod +x "$OUTDIR/replay.sh"

  cat > "$SUMMARY_FILE" <<EOF
{
  "backend": "script",
  "model": "$MODEL",
  "effort": "$EFFORT",
  "workdir": "$WORKDIR",
  "prompt": "$PROMPT_FILE",
  "timing": "$OUTDIR/terminal.timing",
  "input": "$OUTDIR/terminal.in",
  "output": "$OUTDIR/terminal.out",
  "replay": "$OUTDIR/replay.sh",
  "sentinel": "$SENTINEL"
}
EOF
}

if [[ "$DRY_RUN" != "1" ]]; then
  reserve_outdir
fi

prepare_self_test_bin
build_codex_cmd
print_plan
if [[ "$DRY_RUN" == "1" ]]; then
  exit 0
fi

case "$BACKEND" in
  agent-tty) run_agent_tty_backend ;;
  script) run_script_backend ;;
esac

echo "capture complete: $SUMMARY_FILE"
