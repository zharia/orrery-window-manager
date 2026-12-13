#!/usr/bin/env bash
# Bounded X protocol capture for issue #90 (Chromium toolbar menu).
#
# Records one xscope trace of Xwayland while the operator performs exactly two
# physical actions on the VT session, then extracts popup map/unmap cycles and
# posts a bounded summary to the issue. The trace itself is never uploaded.
#
# Modes:
#   * session mode (ORRERY_CAPTURE_SESSION=1) is started by run.sh: it waits
#     for the Xwayland socket, runs until run.sh writes the stop file, and is
#     bounded by a long backstop so a live X connection is never cut
#   * standalone mode (ORRERY_X11_MENU_CAPTURE=1) keeps the hard wall-clock
#     timeout (ORRERY_CAPTURE_TIMEOUT, default 420 s) and trace-size cap
#     (ORRERY_CAPTURE_MAX_BYTES, default 64 MiB)
#
# Scope limits honoured here:
#   * never runs unless enabled by run.sh or ORRERY_X11_MENU_CAPTURE=1
#   * no syscall tracing, no screenshots, no profiling, no full-log upload
#   * only the bounded extractor output and the decoder warning are reported
#
# One-time hardware action (physical input on the VT; XTEST/xdotool are dead
# on this Xwayland):
#   1. Run bash run.sh (it starts this capture and the traced Chromium).
#   2. Right-click a page, then right-click one of that menu's items
#      (working context-menu cycle).
#   3. Click the toolbar ... button, wait ~2 s, click elsewhere
#      (failing toolbar-menu cycle).
set -euo pipefail

if [[ "${ORRERY_X11_MENU_CAPTURE:-0}" != "1" ]]; then
  echo "capture-x11-menu-cycles.sh: opt-in only; re-run with ORRERY_X11_MENU_CAPTURE=1." >&2
  echo "No trace was started and no port was opened." >&2
  exit 0
fi

ROOT="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/../.." && pwd)"
REPO="${ORRERY_GITHUB_REPOSITORY:-zharia/orrery-window-manager}"
ISSUE="${ORRERY_GITHUB_ISSUE:-90}"
DISPLAY_NUMBER="${ORRERY_X11_DISPLAY:-2}"
# Session mode (ORRERY_CAPTURE_SESSION=1, used by run.sh) is bounded by the
# compositor session itself: the bridge is stopped when the stop file appears
# or when the script is signalled, and the standalone timeout/size caps are
# replaced by a long backstop so a live X connection is never cut mid-session.
SESSION_MODE="${ORRERY_CAPTURE_SESSION:-0}"
SOCKET_WAIT_SECONDS="${ORRERY_CAPTURE_SOCKET_WAIT:-180}"
SESSION_BACKSTOP_SECONDS="${ORRERY_CAPTURE_SESSION_TIMEOUT:-14400}"
TIMEOUT_SECONDS="${ORRERY_CAPTURE_TIMEOUT:-420}"
MAX_TRACE_BYTES="${ORRERY_CAPTURE_MAX_BYTES:-67108864}" # 64 MiB
SOCKET="/tmp/.X11-unix/X${DISPLAY_NUMBER}"

for cmd in socat xscope python3 stat; do
  command -v "$cmd" >/dev/null 2>&1 || {
    echo "capture-x11-menu-cycles.sh: required command missing: $cmd" >&2
    exit 1
  }
done
if [[ ! -S "$SOCKET" ]]; then
  if [[ "$SESSION_MODE" == "1" ]]; then
    # run.sh starts the capture before the compositor spawns Xwayland.
    waited=0
    while [[ ! -S "$SOCKET" && "$waited" -lt "$SOCKET_WAIT_SECONDS" ]]; do
      sleep 1
      waited=$((waited + 1))
    done
  fi
  [[ -S "$SOCKET" ]] || {
    echo "capture-x11-menu-cycles.sh: Xwayland socket not found: $SOCKET" >&2
    exit 1
  }
fi
[[ "$TIMEOUT_SECONDS" =~ ^[0-9]+$ && "$MAX_TRACE_BYTES" =~ ^[0-9]+$ ]] || {
  echo "capture-x11-menu-cycles.sh: timeout/size bounds must be non-negative integers." >&2
  exit 1
}
# Fail closed if the bridge ports are already taken: two xscope instances
# would interleave two sessions in one file and destroy cycle correlation.
if (exec 3<>"/dev/tcp/127.0.0.1/6012") 2>/dev/null || (exec 3<>"/dev/tcp/127.0.0.1/6013") 2>/dev/null; then
  echo "capture-x11-menu-cycles.sh: port 6012 or 6013 already in use; refusing to capture." >&2
  exit 1
fi

STAMP="$(date -u +%Y%m%dT%H%M%SZ)"
DIR="${ORRERY_CAPTURE_DIR:-/tmp/opencode/issue90-capture-${STAMP}}"
mkdir -p "$DIR"
TRACE="$DIR/trace.txt"
ERRLOG="$DIR/trace.err"

SOCAT_PID=""
XSCOPE_PID=""
cleanup() {
  [[ -n "$XSCOPE_PID" ]] && kill "$XSCOPE_PID" 2>/dev/null || true
  [[ -n "$SOCAT_PID" ]] && kill "$SOCAT_PID" 2>/dev/null || true
  wait 2>/dev/null || true
}
trap cleanup EXIT

socat TCP-LISTEN:6012,reuseaddr,fork "UNIX-CONNECT:${SOCKET}" >/dev/null 2>&1 &
SOCAT_PID=$!
xscope -v2 -i13 -o12 -h127.0.0.1 >"$TRACE" 2>"$ERRLOG" &
XSCOPE_PID=$!

# Bounded readiness probe for xscope's client listener.
ready=0
for _ in $(seq 1 50); do
  if (exec 3<>"/dev/tcp/127.0.0.1/6013") 2>/dev/null; then
    ready=1
    break
  fi
  sleep 0.1
done
if (( ! ready )); then
  echo "capture-x11-menu-cycles.sh: xscope listener on 6013 did not become ready." >&2
  exit 1
fi

if [[ "$SESSION_MODE" == "1" ]]; then
  echo "Session capture started (backstop ${SESSION_BACKSTOP_SECONDS}s)."
else
  echo "Capture running for at most ${TIMEOUT_SECONDS}s (trace cap ${MAX_TRACE_BYTES} bytes)."
fi
echo "Artifacts: $DIR"
echo
if [[ "$SESSION_MODE" == "1" ]]; then
  echo "Session-bound capture: run.sh launches Chromium through this bridge and"
  echo "stops the capture when the compositor exits. Perform the two physical"
  echo "actions on the VT session:"
  echo "  1. Right-click a page, then right-click one item of that context menu."
  echo "  2. Click the toolbar menu button, wait ~2 s, then click elsewhere."
else
  echo "Perform the one-time hardware action on the VT session now:"
  echo "  1. Launch Chromium through the bridge:"
  echo "       env -u WAYLAND_DISPLAY -u XDG_SESSION_TYPE DISPLAY=localhost:13.0 \\"
  echo "         chromium --ozone-platform=x11 --incognito \\"
  echo "           --user-data-dir=$DIR/profile --no-first-run \\"
  echo "           --window-size=1300,1007 --window-position=0,0 about:blank"
  echo "  2. Right-click a page, then right-click one item of that context menu."
  echo "  3. Click the toolbar menu button, wait ~2 s, then click elsewhere."
fi
echo

# Session mode waits for the stop file (written by run.sh) or a signal; the
# standalone mode keeps its wall-clock and trace-size caps.
stop_requested=0
request_stop() { stop_requested=1; }
trap request_stop TERM INT HUP
if [[ "$SESSION_MODE" == "1" ]]; then
  deadline=$((SECONDS + SESSION_BACKSTOP_SECONDS))
else
  deadline=$((SECONDS + TIMEOUT_SECONDS))
fi
stopped=""
while kill -0 "$XSCOPE_PID" 2>/dev/null; do
  if (( stop_requested )); then
    stopped="signal received"
    break
  fi
  if [[ "$SESSION_MODE" == "1" && -e "$DIR/stop" ]]; then
    stopped="stop file (compositor session ended)"
    break
  fi
  if (( SECONDS >= deadline )); then
    if [[ "$SESSION_MODE" == "1" ]]; then
      stopped="session backstop ${SESSION_BACKSTOP_SECONDS}s"
    else
      stopped="timeout ${TIMEOUT_SECONDS}s"
    fi
    break
  fi
  if [[ "$SESSION_MODE" != "1" ]]; then
    size="$(stat -c%s -- "$TRACE" 2>/dev/null || echo 0)"
    if (( size >= MAX_TRACE_BYTES )); then
      stopped="trace size cap ${MAX_TRACE_BYTES} bytes"
      break
    fi
  fi
  sleep 1
done
if [[ -z "$stopped" ]]; then
  stopped="xscope exited early"
fi
cleanup
XSCOPE_PID=""
SOCAT_PID=""

if [[ ! -s "$TRACE" ]]; then
  echo "capture-x11-menu-cycles.sh: no trace produced ($stopped)." >&2
  exit 1
fi

CYCLES="$DIR/cycles.txt"
python3 "$ROOT/scripts/diagnostics/extract-x11-menu-cycles.py" "$TRACE" \
  --max-cycles 8 --max-events 8 --max-lines 240 >"$CYCLES" || {
  echo "capture-x11-menu-cycles.sh: cycle extraction failed; raw trace kept at $TRACE" >&2
  exit 1
}

LINES="$(wc -l <"$TRACE" | tr -d ' ')"
BYTES="$(stat -c%s -- "$TRACE")"
echo "Stopped: $stopped"
echo "Trace: $LINES lines, $BYTES bytes at $TRACE"
echo "Cycles: $CYCLES"
echo
cat "$CYCLES"

# Bounded issue report: summary only, never the trace itself.
command -v gh >/dev/null 2>&1 || { echo "gh not installed; skipping issue report."; exit 0; }
gh auth status >/dev/null 2>&1 || { echo "gh not authenticated; skipping issue report."; exit 0; }
COMMIT="$(git -C "$ROOT" rev-parse --short HEAD 2>/dev/null || echo unknown)"
BODY="$(
  {
    echo "## ORRERY X11 menu cycle capture (bounded)"
    echo
    printf -- '- **UTC:** %s\n- **Commit:** `%s`\n- **Stop reason:** %s\n' \
      "$STAMP" "$COMMIT" "$stopped"
    printf -- '- **Trace:** %s lines / %s bytes (local only, not uploaded)\n' "$LINES" "$BYTES"
    echo
    echo "### Extracted popup cycles"
    echo
    echo '~~~text'
    cat "$CYCLES"
    echo '~~~'
    echo
    echo "### Decoder warnings (first 10 lines)"
    echo
    echo '~~~text'
    head -n 10 "$ERRLOG" 2>/dev/null || true
    echo '~~~'
  }
)"
if URL="$(gh issue comment "$ISSUE" --repo "$REPO" --body "$BODY" 2>&1)"; then
  echo "Bounded capture summary delivered to $REPO#$ISSUE."
else
  echo "Issue report upload failed: $URL" >&2
  exit 1
fi
