#!/usr/bin/env bash
# Lässt nur fertige Versionen von 1.x durch: scripts/release-tag.sh <tag>
#
# Hier entstehen nur Korrekturen an 1.x. Version 2 erscheint aus `main`; mit `--target 1.x` bekäme
# npm sonst den Code von 1.x unter der Nummer von Version 2. Der Commit muss auf dem Zweig `1.x`
# liegen, damit nichts erscheint, was dort nie geprüft wurde.
set -euo pipefail

tag="${1:-}"
halt() {
  echo "::error::$1 Es wird nichts veröffentlicht. Release und Tag löschen, dann $2" >&2
  exit 1
}

if [[ "$tag" =~ ^v?1\.[0-9]+\.[0-9]+- ]]; then
  halt "Der Tag \"$tag\" ist eine Vorversion; aus 1.x erscheinen nur fertige Korrekturen." \
    "eine Version ohne Zusatz nehmen."
fi
if [[ ! "$tag" =~ ^v?1\.[0-9]+\.[0-9]+$ ]]; then
  halt "Der Tag \"$tag\" gehört nicht zu 1.x, zeigt aber auf dessen Code." \
    "gh release create $tag ohne --target 1.x; Version 2 erscheint aus main."
fi
if ! git merge-base --is-ancestor HEAD "${ZWEIG:-origin/1.x}"; then
  halt "Der Commit von \"$tag\" liegt nicht auf dem Zweig 1.x." \
    "gh release create $tag --target 1.x --latest=false."
fi
echo "$tag gehört zu 1.x."
