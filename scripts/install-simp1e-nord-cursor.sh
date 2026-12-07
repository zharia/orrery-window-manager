#!/usr/bin/env bash
# Download and install the upstream Simp1e Nord Xcursor theme for ORRERY.
# User-local only: no sudo, package-manager changes, or system-wide writes.
set -euo pipefail

PROJECT="https://gitlab.com/cursors/simp1e"
TAG="${ORRERY_CURSOR_THEME_TAG:-20250223}"
# The source-code archive contains theme sources, not the compiled Xcursor files.
# GitLab publishes the built themes as artifacts of the tag's build-tag job.
ARTIFACT_URL="$PROJECT/-/jobs/artifacts/$TAG/download?job=build-tag"
THEME_NAME="${ORRERY_CURSOR_THEME:-Simp1e Nord}"
ICON_ROOT="${XDG_DATA_HOME:-$HOME/.local/share}/icons"
DEST="$ICON_ROOT/$THEME_NAME"

for tool in curl unzip tar find cp; do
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

ARTIFACT="$WORK/simp1e-build-artifacts.zip"
echo "Downloading Simp1e built-theme artifacts ($TAG) from GitLab..."
curl --fail --location --silent --show-error --retry 3 \
  "$ARTIFACT_URL" --output "$ARTIFACT"

if ! unzip -tq "$ARTIFACT" >/dev/null; then
  echo "GitLab did not return a valid build-tag artifact archive." >&2
  echo "The artifact may have expired or the upstream job name may have changed." >&2
  exit 1
fi
unzip -q "$ARTIFACT" -d "$WORK/artifacts"

# The CI artifact contains compressed per-theme archives. Unpack them
# recursively, preserving each archive's own directory structure.
while :; do
  FOUND_ARCHIVE=0
  while IFS= read -r -d '' archive; do
    case "$archive" in
      *.tar|*.tar.gz|*.tgz|*.tar.xz|*.txz|*.tar.bz2|*.tbz2)
        marker="$archive.orrery-unpacked"
        [ -e "$marker" ] && continue
        mkdir -p "$archive.contents"
        if tar -xf "$archive" -C "$archive.contents"; then
          : > "$marker"
          FOUND_ARCHIVE=1
        else
          echo "Could not unpack upstream theme archive: $archive" >&2
          exit 1
        fi
        ;;
    esac
  done < <(find "$WORK/artifacts" -type f -print0)
  [ "$FOUND_ARCHIVE" -eq 1 ] || break
done

# Locate a compiled Nord theme by its Xcursor payload and theme metadata.
# Do not assume a particular directory depth or hyphen/space convention.
SOURCE=""
while IFS= read -r -d '' candidate; do
  theme_dir="$(dirname "$(dirname "$candidate")")"
  if [ -f "$theme_dir/index.theme" ]; then
    theme_name="$(basename "$theme_dir")"
    metadata_name="$(sed -n 's/^[[:space:]]*Name[[:space:]]*=[[:space:]]*//p' "$theme_dir/index.theme" | head -n 1)"
    if [[ "$theme_name $metadata_name" =~ [Nn][Oo][Rr][Dd] ]]; then
      SOURCE="$theme_dir"
      break
    fi
  fi
done < <(find "$WORK/artifacts" \( -type f -o -type l \) -path '*/cursors/left_ptr' -print0)

if [ -z "$SOURCE" ]; then
  echo "The GitLab build artifact was downloaded, but no Nord Xcursor theme containing index.theme and cursors/left_ptr was found." >&2
  echo "Artifact contents (first 100 paths):" >&2
  find "$WORK/artifacts" -maxdepth 5 -print | head -n 100 >&2
  exit 1
fi

mkdir -p "$ICON_ROOT"
STAGING="$(mktemp -d "$ICON_ROOT/.simp1e-nord.XXXXXX")"
cp -a "$SOURCE/." "$STAGING/"

if [ ! -f "$STAGING/index.theme" ] || [ ! -e "$STAGING/cursors/left_ptr" ]; then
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
