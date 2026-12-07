#!/usr/bin/env bash
# Download and install the upstream Simp1e Nord Xcursor theme for ORRERY.
# User-local only: no sudo, package-manager changes, or system-wide writes.
set -euo pipefail

PROJECT="https://gitlab.com/cursors/simp1e"
TAG="${ORRERY_CURSOR_THEME_TAG:-20250223}"
ARCHIVE_URL="$PROJECT/-/archive/$TAG/simp1e-$TAG.tar.gz"
THEME_NAME="${ORRERY_CURSOR_THEME:-Simp1e Nord}"
ICON_ROOT="${XDG_DATA_HOME:-$HOME/.local/share}/icons"
DEST="$ICON_ROOT/$THEME_NAME"

for tool in curl tar find; do
  command -v "$tool" >/dev/null 2>&1 || {
    echo "Required command not found: $tool" >&2
    exit 1
  }
done

WORK="$(mktemp -d)"
STAGING=""
cleanup() {
  [ -z "$STAGING" ] || rm -rf -- "$STAGING"
  rm -rf -- "$WORK"
}
trap cleanup EXIT

ARCHIVE="$WORK/simp1e.tar.gz"
echo "Downloading Simp1e cursor theme ($TAG) from upstream..."
curl --fail --location --silent --show-error --retry 3 "$ARCHIVE_URL" --output "$ARCHIVE"
tar -tzf "$ARCHIVE" >/dev/null

SOURCE=""
while IFS= read -r -d '' candidate; do
  theme_dir="$(dirname "$(dirname "$candidate")")"
  theme_base="$(basename "$theme_dir")"
  if [[ "$theme_base" =~ [Nn][Oo][Rr][Dd] ]] && [ -f "$theme_dir/index.theme" ]; then
    SOURCE="$theme_dir"
    break
  fi
done < <(find "$WORK" -type f -path '*/cursors/left_ptr' -print0)

if [ -z "$SOURCE" ]; then
  echo "Could not find a Nord Xcursor theme with index.theme and cursors/left_ptr in the upstream archive." >&2
  exit 1
fi

mkdir -p "$ICON_ROOT"
STAGING="$(mktemp -d "$ICON_ROOT/.simp1e-nord.XXXXXX")"
cp -a "$SOURCE/." "$STAGING/"

if [ ! -f "$STAGING/index.theme" ] || [ ! -f "$STAGING/cursors/left_ptr" ]; then
  echo "Downloaded theme failed post-copy validation; existing installation was left untouched." >&2
  exit 1
fi

if [ -e "$DEST" ]; then
  BACKUP="$DEST.backup.$(date -u +%Y%m%dT%H%M%SZ)"
  mv -- "$DEST" "$BACKUP"
  echo "Previous installation preserved at: $BACKUP"
fi
mv -- "$STAGING" "$DEST"
STAGING=""

echo "Installed: $DEST"
echo "Theme: $THEME_NAME"
echo "Restart ORRERY with: ORRERY_CURSOR_THEME=\"$THEME_NAME\" bash show.sh"
