#!/usr/bin/env bash
# Run one command under bounded, process-tree syscall tracing.
# strace is preferred here: it follows the compositor and its Kitty child,
# needs no privileged attach, and records syscall wall time with -T.
set -uo pipefail

if (( $# < 2 )); then
  echo "usage: run-traced.sh TRACE_DIRECTORY COMMAND [ARG ...]" >&2
  exit 2
fi

TRACE_DIR="$1"
shift
mkdir -p "$TRACE_DIR"
TRACE_PREFIX="$TRACE_DIR/strace"
SUMMARY="$TRACE_DIR/strace-summary.txt"

if ! command -v strace >/dev/null 2>&1; then
  echo "SYSCALL_TRACE=unavailable (strace not installed)"
  exit 127
fi

echo "SYSCALL_TRACE=starting"
echo "Trace directory: $TRACE_DIR"
echo "Trace scope: compositor process tree, including automatically launched clients"
echo "Trace mode: timestamps, syscall duration, fd paths; selected blocking and graphics syscalls"

# Avoid tracing every tiny read/write in the hot path. Include the operations
# that can block, fault, allocate/map memory, communicate, or enter DRM/GBM.
strace -ff -ttt -T -yy -s 96 -o "$TRACE_PREFIX" \
  -e trace=%file,%memory,%network,%ipc,ioctl,futex,epoll_wait,poll,ppoll,read,write,recvmsg,sendmsg,clock_nanosleep,nanosleep \
  -- "$@"
status=$?

{
  echo "ORRERY syscall trace summary"
  echo "Exit status: $status"
  echo "Trace files: $TRACE_PREFIX.<pid>"
  echo "Slow syscalls (>= 5 ms), sorted by duration:"
  awk '
    /<[0-9.]+>$/ {
      line=$0
      duration=line
      sub(/^.*</, "", duration)
      sub(/>$/, "", duration)
      if ((duration + 0) >= 0.005) {
        printf "%.6f %s\\n", duration, line
      }
    }
  ' "$TRACE_PREFIX".* 2>/dev/null | sort -nr | head -n 100
} > "$SUMMARY"

cat "$SUMMARY"
echo "SYSCALL_TRACE=complete summary=$SUMMARY"
exit "$status"
