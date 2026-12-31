#!/bin/bash
# Launches a built Selects.app on a temporary library, files a screenshot into the watched folder,
# checks that the app picked it up, and photographs the screen.  Usage: scripts/mac-smoke.sh Selects.app
set -euo pipefail
APP="$1"; HERE="$(cd "$(dirname "$0")/.." && pwd)"; OUT="$HERE/smoke"; mkdir -p "$OUT"
LIB="$(mktemp -d)"; mkdir "$LIB/shots"
codesign --verify --deep --strict "$APP"
SELECTS_HOME="$LIB/lib" SELECTS_SHOTS="$LIB/shots" "$APP/Contents/MacOS/selects" > "$OUT/app.log" 2>&1 & PID=$!
trap 'kill $PID 2>/dev/null || true' EXIT
sleep 8; kill -0 $PID
screencapture -x "$OUT/1-welcome.png" || echo "This Mac doesn't allow taking screenshots here."
DB="$(find "$LIB/lib" -name '*.db' -o -name '*.sqlite' | head -1)"; echo "Library: $DB"
# The first run waits for the person to agree to a folder, so add it here the way the button does.
sqlite3 "$DB" "INSERT INTO folders(path,recursive,only_shots) VALUES('$LIB/shots',0,1);"
kill $PID; wait $PID 2>/dev/null || true
SELECTS_HOME="$LIB/lib" SELECTS_SHOTS="$LIB/shots" "$APP/Contents/MacOS/selects" >> "$OUT/app.log" 2>&1 & PID=$!
sleep 5; cp "$HERE/src-tauri/fixtures/chat.png" "$LIB/shots/Screenshot 2026-12-31 at 10.00.00.png"
for _ in $(seq 30); do
  R="$(sqlite3 "$DB" "SELECT name || '|' || thumb || '|' || text FROM shots;" | tr '\n' ' ')"
  case "$R" in *Harbour*) break ;; esac; sleep 1
done
echo "Indexed: $R"
screencapture -x "$OUT/2-library.png" || true
case "$R" in *Harbour*) echo "OK: found, previewed and read." ;; *) cat "$OUT/app.log"; exit 1 ;; esac
