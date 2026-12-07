#!/usr/bin/env bash
# One-command entry point for the DRM/libseat diagnostic.
# From the repository root, run: bash diag.sh
set -euo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null)" || {
  echo "Run this from inside the ORRERY repository checkout." >&2
  exit 2
}
cd "$ROOT"

# Keep the checkout current so the diagnostic includes the latest probes.
git pull --ff-only

# This machine's selected primary DRM node. Override only if the node differs:
# ORRERY_DRM_DEVICE=/dev/dri/card0 bash diag.sh
export ORRERY_DRM_DEVICE="${ORRERY_DRM_DEVICE:-/dev/dri/card1}"

exec bash scripts/diagnostics/drm-acquisition.sh
