#!/usr/bin/env bash
# Prefer low-overhead CPU call-stack sampling. Fall back to strace when perf
# is unavailable or the host denies performance-counter access.
set -uo pipefail

if (( $# < 2 )); then
  echo "usage: run-profiled.sh TRACE_DIRECTORY COMMAND [ARG ...]" >&2
  exit 2
fi

TRACE_DIR="$1"
shift
mkdir -p "$TRACE_DIR"

if command -v perf >/dev/null 2>&1 && perf stat -e task-clock -- true >/dev/null 2>&1; then
  DATA="$TRACE_DIR/perf.data"
  REPORT="$TRACE_DIR/perf-report.txt"
  echo "CPU_PROFILE=starting"
  echo "Profile mode: inherited process-tree CPU-clock samples with DWARF call stacks"
  echo "Sampling frequency: 99 Hz; scope: compositor and spawned clients"
  TRACE_PREFIX="$TRACE_DIR/strace"
  if command -v strace >/dev/null 2>&1; then
    echo "Syscall tracing: enabled alongside CPU sampling (diagnostic overhead expected)"
    strace -ff -ttt -T -yy -s 96 -o "$TRACE_PREFIX" \
      -e trace=%file,%memory,%network,%ipc,ioctl,futex,epoll_wait,poll,ppoll,read,write,recvmsg,sendmsg,clock_nanosleep,nanosleep \
      -- perf record --inherit -e cpu-clock:u -F 99 --call-graph dwarf,8192 \
      -o "$DATA" -- "$@"
    status=$?
    SUMMARY="$TRACE_DIR/strace-summary.txt"
    {
      echo "ORRERY syscall trace summary (strace overhead applies)"
      echo "Exit status: $status"
      echo "Slow syscalls (>= 5 ms), sorted by duration:"
      awk '
        /<[0-9.]+>$/ {
          line=$0
          duration=line
          sub(/^.*</, "", duration)
          sub(/>$/, "", duration)
          if ((duration + 0) >= 0.005) printf "%.6f %s\n", duration, line
        }
      ' "$TRACE_PREFIX".* 2>/dev/null | sort -nr | head -n 30
    } > "$SUMMARY"
    cat "$SUMMARY"
    echo "SYSCALL_TRACE=complete summary=$SUMMARY"
  else
    perf record --inherit -e cpu-clock:u -F 99 --call-graph dwarf,8192 \
      -o "$DATA" -- "$@"
    status=$?
    echo "SYSCALL_TRACE=unavailable (strace not installed)"
  fi

  if [[ -s "$DATA" ]]; then
    {
      echo "ORRERY CPU profile report"
      echo "Exit status: $status"
      echo "Profile data: $DATA"
      echo
      perf report --stdio --header --children --sort comm,dso,symbol \
        --percent-limit 0.5 --call-graph fractal,0.5,caller -i "$DATA"
    } > "$REPORT" 2>&1
    sed -n '1,100p' "$REPORT"
    echo "CPU_PROFILE_REPORT=first-100-lines full_report=$REPORT"
    echo "CPU_PROFILE=complete report=$REPORT data=$DATA"
  else
    echo "CPU_PROFILE=failed (perf produced no sample data); see $DATA"
  fi
  exit "$status"
fi

echo "CPU_PROFILE=unavailable (perf missing or performance counters denied); falling back to syscall tracing"
exec bash scripts/diagnostics/run-traced.sh "$TRACE_DIR" "$@"
