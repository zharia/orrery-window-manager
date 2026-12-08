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
  STAT="$TRACE_DIR/perf-stat.txt"

  echo "CPU_PROFILE=starting"
  echo "Profile mode: inherited process-tree CPU-clock samples with DWARF call stacks"
  echo "Sampling frequency: 99 Hz; scope: compositor and spawned clients"
  perf stat -e task-clock,cycles,instructions,context-switches,cpu-migrations,page-faults \
    -o "$STAT" -- \
    perf record --inherit -e cpu-clock:u -F 99 --call-graph dwarf,8192 \
      -o "$DATA" -- "$@"
  status=$?

  if [[ -s "$DATA" ]]; then
    {
      echo "ORRERY CPU profile report"
      echo "Exit status: $status"
      echo "Profile data: $DATA"
      echo
      perf report --stdio --header --children --sort comm,dso,symbol \
        --percent-limit 0.5 --call-graph fractal,0.5,caller -i "$DATA"
    } > "$REPORT" 2>&1
    cat "$STAT" 2>/dev/null
    cat "$REPORT"
    echo "CPU_PROFILE=complete report=$REPORT data=$DATA"
  else
    echo "CPU_PROFILE=failed (perf produced no sample data); see $STAT"
  fi
  exit "$status"
fi

echo "CPU_PROFILE=unavailable (perf missing or performance counters denied); falling back to syscall tracing"
exec bash scripts/diagnostics/run-traced.sh "$TRACE_DIR" "$@"
