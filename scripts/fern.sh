#!/usr/bin/env bash
# Prüfungen auf GitHub Actions statt auf dem eigenen Rechner.
#
# Allgemein: Das Skript kennt kein bestimmtes Projekt. Es braucht nur git, gh und
# mindestens einen Workflow und lässt sich unverändert in andere Repos kopieren.
# Hilfe: scripts/fern.sh hilfe
set -euo pipefail

WARTEN_MIN="${FERN_WARTEN_MIN:-45}"   # höchstens so lange auf Läufe warten
ANLAUF_SEK="${FERN_ANLAUF_SEK:-90}"   # so lange darf es dauern, bis GitHub einen Lauf anlegt
TAKT_SEK="${FERN_TAKT_SEK:-10}"       # Abstand der Abfragen
LOG_ZEILEN="${FERN_LOG_ZEILEN:-60}"   # Zeilen je gescheitertem Lauf

ende() { echo "FEHLER: $*" >&2; exit 2; }

hilfe() {
  cat <<'H'
Prüft den gepushten Stand des Branches auf GitHub Actions und meldet das Ergebnis.

  scripts/fern.sh check [--warten=<min>]         alle Läufe des aktuellen Commits abwarten
  scripts/fern.sh starten <workflow> [name=wert …] [--warten=<min>]
                                                 Workflow von Hand starten und abwarten
  scripts/fern.sh status                         Stand der Läufe, ohne zu warten
  scripts/fern.sh log                            Fehlerausgabe der gescheiterten Läufe
  scripts/fern.sh hilfe

Rückgabe: 0 grün, 1 rot, 2 falsche Bedienung oder nicht gepusht, 3 Zeit abgelaufen.
Rot bleibt rot: Das Skript startet nie von selbst neu.
Umgebung: FERN_WARTEN_MIN, FERN_ANLAUF_SEK, FERN_TAKT_SEK, FERN_LOG_ZEILEN
H
}

# Geprüft wird nur, was auf GitHub liegt. Sonst gälte das Ergebnis für einen anderen Stand.
stand_pruefen() {
  BRANCH="$(git symbolic-ref --quiet --short HEAD)" || ende "Kein Branch ausgecheckt."
  [ -z "$(git status --porcelain)" ] || ende "Es gibt nicht committete Änderungen."
  SHA="$(git rev-parse HEAD)"
  local fern
  fern="$(git ls-remote --heads origin "refs/heads/$BRANCH" | cut -f1)"
  [ -n "$fern" ] || ende "Branch $BRANCH ist noch nicht gepusht."
  [ "$fern" = "$SHA" ] || ende "origin/$BRANCH steht auf einem anderen Commit. Erst pushen oder holen."
}

# Je Workflow der neueste Lauf dieses Commits: Kennung, Status, Ergebnis, Name (Tab-getrennt)
laeufe() {
  gh run list --commit "$SHA" --limit 50 \
    --json databaseId,workflowName,status,conclusion,createdAt \
    --jq 'group_by(.workflowName) | map(max_by(.createdAt)) | .[]
          | [.databaseId, .status, (if (.conclusion // "") == "" then "-" else .conclusion end), .workflowName] | @tsv'
}

ergebnis_ok() { case "$1" in success | skipped | neutral) return 0 ;; *) return 1 ;; esac; }

log_zeigen() { # <kennung> <name>
  echo "--- $2: https://github.com/$(gh repo view --json nameWithOwner --jq .nameWithOwner)/actions/runs/$1"
  gh run view "$1" --log-failed 2>/dev/null | cut -f3- | sed -E $'s/\x1b\\[[0-9;]*m//g; s/^[0-9T:.-]+Z //' |
    tail -n "$LOG_ZEILEN" || true
}

# Wartet auf die übergebene Abfrage, bis alles fertig ist. Ausgabe nur, wenn sich etwas ändert.
abwarten() { # <funktion, die Läufe ausgibt>
  local start=$SECONDS zuletzt="" jetzt offen rot=0 kennung status ergebnis name
  while :; do
    jetzt="$("$1")" || { echo "GitHub antwortet nicht, neuer Versuch."; jetzt=""; }
    if [ -n "$jetzt" ]; then
      if [ "$jetzt" != "$zuletzt" ]; then
        while IFS=$'\t' read -r kennung status ergebnis name; do
          printf '  %-12s %-10s %s\n' "$status" "$ergebnis" "$name"
        done <<<"$jetzt"
        zuletzt="$jetzt"
      fi
      offen="$(cut -f2 <<<"$jetzt" | grep -cv '^completed$' || true)"
      # Weitere Workflows können kurz nach dem ersten erscheinen, deshalb nicht sofort aufhören.
      if [ "$offen" = 0 ] && [ $((SECONDS - start)) -ge "$((TAKT_SEK * 2))" ]; then break; fi
    elif [ $((SECONDS - start)) -ge "$ANLAUF_SEK" ]; then
      ende "Für diesen Commit gibt es keinen Lauf. Fehlt ein PR, oder startet der Workflow nur von Hand?"
    fi
    if [ $((SECONDS - start)) -ge $((WARTEN_MIN * 60)) ]; then
      echo "Nach $WARTEN_MIN Minuten noch nicht fertig."; exit 3
    fi
    sleep "$TAKT_SEK"
  done
  while IFS=$'\t' read -r kennung status ergebnis name; do
    ergebnis_ok "$ergebnis" || { rot=1; log_zeigen "$kennung" "$name"; }
  done <<<"$zuletzt"
  if [ "$rot" = 0 ]; then echo "GRÜN: ${SHA:0:9} ($BRANCH)"; else echo "ROT: ${SHA:0:9} ($BRANCH)"; fi
  return "$rot"
}

ein_lauf() {
  gh run view "$LAUF" --json databaseId,workflowName,status,conclusion \
    --jq '[.databaseId, .status, (if (.conclusion // "") == "" then "-" else .conclusion end), .workflowName] | @tsv'
}

starten() { # <workflow> [name=wert …]
  local workflow="$1" vorher seit=$SECONDS felder=()
  shift
  while [ $# -gt 0 ]; do
    case "$1" in *=*) felder+=(-f "$1") ;; *) ende "Unbekannte Angabe: $1" ;; esac
    shift
  done
  neuester() { gh run list --workflow "$workflow" --branch "$BRANCH" --event workflow_dispatch --limit 1 --json databaseId --jq '.[0].databaseId // 0'; }
  vorher="$(neuester)" || ende "Workflow $workflow nicht gefunden."
  gh workflow run "$workflow" --ref "$BRANCH" ${felder[@]+"${felder[@]}"} || ende "Start abgelehnt. Hat $workflow den Auslöser workflow_dispatch?"
  while LAUF="$(neuester)"; [ "$LAUF" = "$vorher" ]; do
    [ $((SECONDS - seit)) -lt "$ANLAUF_SEK" ] || ende "GitHub hat keinen Lauf angelegt."
    sleep "$TAKT_SEK"
  done
  abwarten ein_lauf
}

befehl="${1:-hilfe}"
[ $# -eq 0 ] || shift
angaben=()
for a in "$@"; do
  case "$a" in
    --warten=*) WARTEN_MIN="${a#*=}"; case "$WARTEN_MIN" in '' | *[!0-9]*) ende "--warten braucht Minuten." ;; esac ;;
    *) angaben+=("$a") ;;
  esac
done
set -- ${angaben[@]+"${angaben[@]}"}

case "$befehl" in
  hilfe | help | -h | --help) hilfe; exit 0 ;;
  check | status | log | starten) ;;
  *) hilfe >&2; ende "Unbekannter Befehl: $befehl" ;;
esac
command -v gh >/dev/null || ende "gh fehlt (https://cli.github.com)."
cd "$(git rev-parse --show-toplevel)"
stand_pruefen

case "$befehl" in
  check) [ $# = 0 ] || ende "Unbekannte Angabe: $*"; abwarten laeufe ;;
  status) laeufe | while IFS=$'\t' read -r _ s e n; do printf '  %-12s %-10s %s\n' "$s" "$e" "$n"; done ;;
  log) laeufe | while IFS=$'\t' read -r k s e n; do [ "$s" != completed ] || ergebnis_ok "$e" || log_zeigen "$k" "$n"; done ;;
  starten) [ $# -ge 1 ] || ende "Welcher Workflow?"; starten "$@" ;;
esac
