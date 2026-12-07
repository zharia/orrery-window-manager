#!/usr/bin/env bash
# Run ORRERY's real DRM diagnostic renderer on the active Linux VT.
# This applies a KMS modeset and continuously presents GBM-backed frames.
set -euo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null)" || {
  echo "Run this from inside the ORRERY repository checkout." >&2
  exit 2
}
cd "$ROOT"

git pull --ff-only

DEVICE="${ORRERY_DRM_DEVICE:-/dev/dri/card1}"
if [ ! -c "$DEVICE" ]; then
  echo "DRM device is not a character device: $DEVICE" >&2
  exit 2
fi

if ! command -v fgconsole >/dev/null 2>&1; then
  echo "fgconsole is required; run this from a Linux virtual terminal (for example Ctrl+Alt+F4)." >&2
  exit 2
fi
ACTIVE_VT="$(fgconsole)"
CURRENT_TTY="$(tty 2>/dev/null || true)"
case "$CURRENT_TTY" in
  /dev/tty[0-9]*)
    REQUESTED_VT="${CURRENT_TTY#/dev/tty}"
    if [ "$REQUESTED_VT" != "$ACTIVE_VT" ]; then
      echo "This shell is on VT$REQUESTED_VT but VT$ACTIVE_VT is active. Switch to the active VT and retry." >&2
      exit 2
    fi
    ;;
  *)
    echo "Refusing to modeset from a graphical terminal ($CURRENT_TTY). Switch to the active Linux VT first (for example Ctrl+Alt+F4)." >&2
    exit 2
    ;;
esac

STAMP="$(date -u +%Y%m%dT%H%M%SZ)"
OUT="$ROOT/reports/presentation/$STAMP"
mkdir -p "$OUT"
{
  echo "ORRERY live DRM presentation test"
  echo "UTC: $STAMP"
  echo "Repository revision: $(git rev-parse HEAD)"
  echo "DRM device: $DEVICE"
  echo "Active VT: $ACTIVE_VT"
  echo
  echo "This test applies a real KMS modeset and presents GBM-backed diagnostic frames."
  echo "Press Ctrl-C to stop and release ORRERY's DRM resources."
  echo
} | tee "$OUT/README.txt"

set +e
LIBSEAT_LOGLEVEL=debug RUST_BACKTRACE=1 ORRERY_DRM_DEVICE="$DEVICE" \
  cargo run --manifest-path rust/Cargo.toml -p orrery-compositor -- --monitor-drm 2>&1 | tee "$OUT/monitor-drm.txt"
STATUS=${PIPESTATUS[0]}
set -e

echo "EXIT_STATUS=$STATUS" | tee -a "$OUT/monitor-drm.txt"
echo "Presentation log: ${OUT#"$ROOT"/}"
exit "$STATUS"
