#!/usr/bin/env bash
# Test für fern.sh: echtes git mit lokalem Bare-Repo, gh als Attrappe. Ohne Netz.
set -u
skript="$(cd "$(dirname "$0")" && pwd)/fern.sh"
tmp="$(mktemp -d)"; trap 'rm -rf "$tmp"' EXIT
fehler=0
pruefe() { if [ "$2" = "$3" ]; then echo "ok   $1"; else echo "FEHL $1: erwartet «$2», erhalten «$3»"; fehler=1; fi; }
enthaelt() { if grep -q -- "$2" "$tmp/aus"; then echo "ok   $1"; else echo "FEHL $1: «$2» fehlt in:"; cat "$tmp/aus"; fehler=1; fi; }
export GIT_AUTHOR_NAME=T GIT_AUTHOR_EMAIL=t@example.com GIT_COMMITTER_NAME=T GIT_COMMITTER_EMAIL=t@example.com
export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_NOSYSTEM=1
export FERN_TAKT_SEK=0 FERN_ANLAUF_SEK=1
export FAKE="$tmp/fake"; mkdir -p "$FAKE/bin"
cat > "$FAKE/bin/gh" <<'G'
#!/usr/bin/env bash
echo "gh $*" >> "$FAKE/log"
case "$1 $2" in
  "run list")
    case "$*" in *--workflow*) cat "$FAKE/neuester" ;; *)
      n=$(($(cat "$FAKE/n" 2>/dev/null || echo 0) + 1)); echo "$n" > "$FAKE/n"
      if [ -f "$FAKE/laeufe.$n" ]; then cat "$FAKE/laeufe.$n"; else cat "$FAKE/laeufe" 2>/dev/null; fi ;; esac ;;
  "run view") case "$*" in *--log-failed*) printf 'job\tschritt\t2026-01-01T00:00:00.0Z Test kaputt\n' ;; *) cat "$FAKE/lauf" ;; esac ;;
  "repo view") echo wer/was ;;
  "workflow run") echo 8 > "$FAKE/neuester" ;;
  *) exit 9 ;;
esac
G
chmod +x "$FAKE/bin/gh"; PATH="$FAKE/bin:$PATH"
git init -q --bare -b main "$tmp/origin.git"; git init -q -b main "$tmp/repo"
cd "$tmp/repo" || exit 1
echo a > a; git add -A; git commit -qm a; git remote add origin "$tmp/origin.git"
lauf() { rm -f "$FAKE/n"; bash "$skript" "$@" > "$tmp/aus" 2>&1; echo $?; }

pruefe "nicht gepusht" 2 "$(lauf check)"; enthaelt "nicht gepusht: Grund" "noch nicht gepusht"
git push -q -u origin main
printf '1\tcompleted\tsuccess\tCI\n2\tcompleted\tskipped\tDocs\n' > "$FAKE/laeufe"
pruefe "grün" 0 "$(lauf check)"; enthaelt "grün: Meldung" "GRÜN"
printf '1\tin_progress\t-\tCI\n' > "$FAKE/laeufe.1"
pruefe "wartet auf laufende" 0 "$(lauf check)"; enthaelt "wartet: zeigt Zwischenstand" "in_progress"
rm "$FAKE/laeufe.1"
printf '1\tcompleted\tfailure\tCI\n2\tcompleted\tsuccess\tDocs\n' > "$FAKE/laeufe"
pruefe "rot" 1 "$(lauf check)"; enthaelt "rot: Ausgabe des Fehlers" "^Test kaputt"
pruefe "abgebrochen gilt nicht als grün" 1 "$(printf '1\tcompleted\tcancelled\tCI\n' > "$FAKE/laeufe"; lauf check)"
: > "$FAKE/laeufe"
pruefe "kein Lauf" 2 "$(lauf check)"; enthaelt "kein Lauf: Grund" "keinen Lauf"
printf '1\tin_progress\t-\tCI\n' > "$FAKE/laeufe"
pruefe "Zeit abgelaufen" 3 "$(lauf check --warten=0)"
echo b > b; pruefe "nicht committet" 2 "$(lauf check)"
git add -A; git commit -qm b; pruefe "Commit nicht gepusht" 2 "$(lauf check)"; enthaelt "nicht gepusht: anderer Stand" "anderen Commit"
git push -q
echo 7 > "$FAKE/neuester"; printf '8\tcompleted\tsuccess\tMessen\n' > "$FAKE/lauf"; : > "$FAKE/log"
pruefe "starten" 0 "$(lauf starten messen.yml groesse=voll)"
pruefe "starten: Felder und Branch" 1 "$(grep -c 'workflow run messen.yml --ref main -f groesse=voll' "$FAKE/log")"
pruefe "starten ohne Workflow" 2 "$(lauf starten)"
pruefe "unbekannter Befehl" 2 "$(lauf quatsch)"
pruefe "startet nie von selbst neu" 0 "$(grep -c 'rerun' "$FAKE/log")"
[ "$fehler" = 0 ] && echo "alles ok"; exit "$fehler"
