#!/usr/bin/env bash
set -euo pipefail

if [[ $# -ne 1 ]]; then
  echo "usage: $0 PATH_TO_ORRERY_COMPOSITOR" >&2
  exit 2
fi

compositor=$(realpath "$1")
runtime_dir=$(mktemp -d)
chmod 700 "$runtime_dir"
server_log=$(mktemp)
server_pid=""
cleanup() {
  if [[ -n "$server_pid" ]] && kill -0 "$server_pid" 2>/dev/null; then
    kill -TERM "$server_pid"
    wait "$server_pid" || true
  fi
  rm -rf "$runtime_dir"
  rm -f "$server_log"
}
trap cleanup EXIT

export XDG_RUNTIME_DIR="$runtime_dir"
"$compositor" --wayland-smoke >"$server_log" 2>&1 &
server_pid=$!

socket=""
for _ in $(seq 1 100); do
  if ! kill -0 "$server_pid" 2>/dev/null; then
    cat "$server_log" >&2
    echo "Wayland smoke server exited before creating its socket" >&2
    exit 1
  fi
  socket=$(find "$runtime_dir" -maxdepth 1 -type s -name 'wayland-*' -printf '%f\n' | head -n 1)
  if [[ -n "$socket" ]]; then break; fi
  sleep 0.05
done
if [[ -z "$socket" ]]; then
  cat "$server_log" >&2
  echo "Timed out waiting for Wayland socket" >&2
  exit 1
fi
export WAYLAND_DISPLAY="$socket"

if ! wayland-info >"$runtime_dir/wayland-info.txt" 2>"$runtime_dir/wayland-info.err"; then
  cat "$server_log" >&2
  cat "$runtime_dir/wayland-info.err" >&2
  echo "Wayland client registry discovery failed" >&2
  exit 1
fi
for global in wl_compositor wl_subcompositor wl_shm wl_seat xdg_wm_base; do
  if ! grep -Fq "interface: '$global'" "$runtime_dir/wayland-info.txt"; then
    cat "$runtime_dir/wayland-info.txt" >&2
    echo "Expected Wayland global was not advertised: $global" >&2
    exit 1
  fi
done

protocol_xml=/usr/share/wayland-protocols/stable/xdg-shell/xdg-shell.xml
if [[ ! -r "$protocol_xml" ]]; then
  echo "Missing xdg-shell protocol XML: install wayland-protocols" >&2
  exit 1
fi
wayland-scanner client-header "$protocol_xml" "$runtime_dir/xdg-shell-client-protocol.h"
wayland-scanner private-code "$protocol_xml" "$runtime_dir/xdg-shell-protocol.c"
cc -std=c11 -Wall -Wextra -Werror -I"$runtime_dir" \
  scripts/wayland-client-smoke.c "$runtime_dir/xdg-shell-protocol.c" \
  $(pkg-config --cflags --libs wayland-client) \
  -o "$runtime_dir/wayland-client-smoke"
# Start the primary client first: the smoke server injects its keyboard
# sequence into the first mapped toplevel. Wait for that map before starting
# the passive client, which remains independently mapped during the test.
disconnects_before=$(grep -cF "Wayland client disconnected" "$server_log" || true)
"$runtime_dir/wayland-client-smoke" &
primary_client_pid=$!
primary_mapped=0
for _ in $(seq 1 100); do
  if ! kill -0 "$primary_client_pid" 2>/dev/null; then
    wait "$primary_client_pid" || true
    cat "$server_log" >&2
    echo "Primary Wayland XDG/SHM client exited before mapping" >&2
    exit 1
  fi
  mapped_clients=$(grep -cF "Scene toplevel mapped" "$server_log" || true)
  if (( mapped_clients >= 1 )); then
    primary_mapped=1
    break
  fi
  sleep 0.02
done
if (( primary_mapped == 0 )); then
  kill "$primary_client_pid" 2>/dev/null || true
  wait "$primary_client_pid" 2>/dev/null || true
  cat "$server_log" >&2
  echo "Timed out waiting for primary Wayland client to map" >&2
  exit 1
fi

ORRERY_SMOKE_PASSIVE_CLIENT=1 "$runtime_dir/wayland-client-smoke" &
passive_client_pid=$!

if ! wait "$primary_client_pid"; then
  cat "$server_log" >&2
  echo "Primary Wayland XDG/SHM client lifecycle test failed" >&2
  kill "$passive_client_pid" 2>/dev/null || true
  wait "$passive_client_pid" 2>/dev/null || true
  exit 1
fi

if ! wait "$passive_client_pid"; then
  cat "$server_log" >&2
  echo "Second independent Wayland client lifecycle failed" >&2
  exit 1
fi

mapped_clients=$(grep -cF "Scene toplevel mapped" "$server_log" || true)
if (( mapped_clients < 2 )); then
  cat "$server_log" >&2
  echo "Expected two independent mapped Wayland clients, observed $mapped_clients" >&2
  exit 1
fi

if ! grep -Fq "Scene xdg_popup committed:" "$server_log"; then
  cat "$server_log" >&2
  echo "Wayland server did not map and commit the xdg_popup surface" >&2
  exit 1
fi

# The clients have closed their display connections. Give calloop time to observe
# the peer hangup and require ClientData::disconnected to run before shutdown.
disconnects_after=$disconnects_before
for _ in $(seq 1 40); do
  disconnects_after=$(grep -cF "Wayland client disconnected" "$server_log" || true)
  if (( disconnects_after >= disconnects_before + 2 )); then break; fi
  sleep 0.05
done
if (( disconnects_after < disconnects_before + 2 )); then
  cat "$server_log" >&2
  echo "Wayland server did not observe both independent client disconnects" >&2
  exit 1
fi

for scene_event in "Scene toplevel created" "location=(48, 48)" "Scene toplevel mapped" "Scene toplevel unmapped" "Scene toplevel destroyed"; do
  if ! grep -Fq "$scene_event" "$server_log"; then
    cat "$server_log" >&2
    echo "Wayland server did not report expected scene lifecycle event: $scene_event" >&2
    exit 1
  fi
done

kill -TERM "$server_pid"
wait "$server_pid"
server_pid=""
echo "Wayland smoke passed: global discovery, two independent mapped clients, keyboard/pointer capabilities, wl_keyboard keymap/enter/key/leave, XDG configure/ack, SHM attach/detach, scene map/unmap/destroy and orderly shutdown"
