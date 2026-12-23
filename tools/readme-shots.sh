#!/bin/sh
# Refreshes the screenshots in docs/screenshots/ (used by the README and the documentation site)
# from a tools/screenshots.sh run. To add one, copy it there once by hand.
# Only CI screenshots (mock servers) belong there, never photos of a real TV.
#   sh tools/readme-shots.sh <screenshot-dir>
set -eu
ROOT=$(dirname "$(dirname "$(realpath "$0")")")
SRC=${1:?screenshot directory from tools/screenshots.sh}
DEST="$ROOT/docs/screenshots"
missing=0
for file in "$DEST"/*.png; do
  name=$(basename "$file")
  if [ -f "$SRC/$name" ]; then
    cp "$SRC/$name" "$file"
  else
    echo "missing: $name" >&2
    missing=1
  fi
done
exit $missing
