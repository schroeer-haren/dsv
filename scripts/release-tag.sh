#!/usr/bin/env bash
# Lässt nur Tags von 1.x durch: scripts/release-tag.sh <tag>
#
# Hier entstehen nur Korrekturen an 1.x. Version 2 erscheint aus `main`; mit `--target 1.x` bekäme
# npm sonst den Code von 1.x unter der Nummer von Version 2.
set -euo pipefail

tag="${1:-}"
if [[ "$tag" =~ ^v?1\.[0-9]+\.[0-9]+(-[0-9A-Za-z.-]+)?$ ]]; then
  echo "$tag gehört zu 1.x."
  exit 0
fi

echo "::error::Der Tag \"$tag\" gehört nicht zu 1.x, zeigt aber auf den Zweig 1.x. Es wird nichts veröffentlicht. Version 2 erscheint aus main: Release und Tag löschen, dann gh release create $tag ohne --target 1.x" >&2
exit 1
