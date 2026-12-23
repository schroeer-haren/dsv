#!/usr/bin/env bash
# Lässt nur Tags von 1.x durch: scripts/release-tag.sh <tag>
#
# Version 2 erscheint aus dem Zweig `v2`. Ohne `--target v2` legt `gh release create` den Tag auf
# `main` an, und der Ablauf hier veröffentlichte den Code von 1.x als Version 2.
set -euo pipefail

tag="${1:-}"
if [[ "$tag" =~ ^v?1\.[0-9]+\.[0-9]+(-[0-9A-Za-z.-]+)?$ ]]; then
  echo "$tag gehört zu 1.x."
  exit 0
fi

echo "::error::Der Tag \"$tag\" gehört nicht zu 1.x, zeigt aber auf main. Es wird nichts veröffentlicht. Bei Version 2 wurde vermutlich --target v2 vergessen: Release und Tag löschen, dann gh release create $tag --target v2 --prerelease --latest=false" >&2
exit 1
