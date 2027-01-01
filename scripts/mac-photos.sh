#!/bin/bash
# Photographs the built app with the sample library, for the website and for checking it by eye.
#   scripts/mac-photos.sh Selects.app [Selects.dmg]
# Meant for a build machine: it sends keystrokes and replaces the clipboard.
set -uo pipefail
APP="$1"; DMG="${2:-}"; cd "$(dirname "$0")/.."; OUT="$PWD/photos"; mkdir -p "$OUT"
LIB="$(mktemp -d)"; mkdir "$LIB/shots"; LOG="$OUT/log.txt"; : > "$LOG"
say() { echo "$@" | tee -a "$LOG"; }
call() { curl -s http://127.0.0.1:1421 -d "$1"; }
cargo build -q -p selects-devserver
swiftc -o "$LIB/window-id" scripts/window-id.swift
swiftc -o "$LIB/big-screen" scripts/big-screen.swift && "$LIB/big-screen" | tee -a "$LOG"; sleep 2
target/debug/selects-devserver "$LIB/lib" "$LIB/shots" & ENGINE=$!; sleep 2
call "{\"cmd\":\"add_folder\",\"args\":{\"path\":\"$LIB/shots\",\"onlyShots\":true}}" > /dev/null
node demo/seed.mjs .dev/images
prefer() { node scripts/prefer.mjs "$1"; }
keys() { osascript -e "tell application \"System Events\" to $1" 2>&1 | tee -a "$LOG"; }
win() { local id; id="$("$LIB/window-id" Selects "${2:-}")"; say "$1: window ${id:-none}"; [ -n "$id" ] && screencapture -x -o -l "$id" "$OUT/$1.png"; }
for LOOK in light dark; do
  prefer "$LOOK"; sleep 1; kill $ENGINE; wait $ENGINE 2>/dev/null
  SELECTS_HOME="$LIB/lib" SELECTS_SHOTS="$LIB/shots" "$APP/Contents/MacOS/selects" >> "$LOG" 2>&1 & PID=$!
  sleep 9
  keys 'tell process "Selects" to set frontmost to true'
  win "library-$LOOK"
  keys 'keystroke "f" using command down'; sleep 1
  keys 'keystroke "harbour"'; sleep 2
  win "search-$LOOK"
  if [ "$LOOK" = light ]; then
    screencapture -x "$OUT/screen.png"
    keys 'key code 53'; keys 'key code 53'
    keys 'keystroke "s" using {command down, shift down}'; sleep 2; win sweep
    keys 'keystroke "k"'; sleep 0.25; win sweep-keep; sleep 1; keys 'key code 53'
    keys 'keystroke "," using command down'; sleep 2; win settings Settings; screencapture -x "$OUT/settings-screen.png"; keys 'keystroke "w" using command down'
    say "Clipboard before: $(osascript -e 'clipboard info' | cut -c1-90)"; printf before | pbcopy
    cp src-tauri/fixtures/chat.png "$LIB/shots/Screenshot now.png"; sleep 2; screencapture -x "$OUT/panel-screen.png"
    say "Clipboard after a new screenshot file: $(osascript -e 'clipboard info' | cut -c1-90)"
    printf before | pbcopy; N=$(ls ~/Desktop | wc -l)
    keys 'key code 20 using {command down, option down}'; sleep 5; screencapture -x "$OUT/capture-screen.png"
    say "After the capture shortcut: files $N -> $(ls ~/Desktop | wc -l), clipboard: $(osascript -e 'clipboard info' | cut -c1-90)"
  fi
  kill $PID; wait $PID 2>/dev/null
  target/debug/selects-devserver "$LIB/lib" "$LIB/shots" & ENGINE=$!; sleep 2
done
kill $ENGINE
scripts/mac-menubar.sh "$APP" 2>&1 | tee -a "$LOG"
scripts/mac-restart.sh "$APP" 2>&1 | tee -a "$LOG"; cp smoke/{menubar,restart}-*.png "$OUT"
if [ -n "$DMG" ]; then open "$DMG"; sleep 6; screencapture -x "$OUT/dmg-screen.png"; fi
say "Entries in the library, and how many files are listed more than once: $(sqlite3 "$LIB/lib/data/library.db" "SELECT count(*), count(*)-count(DISTINCT name) FROM shots")"
ls -la "$OUT"
