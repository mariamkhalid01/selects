#!/bin/bash
# Checks “Menu bar only” with a built app: out of the Dock while closed, in it while a window is open,
# and still capturing in between.  Usage: scripts/mac-menubar.sh Selects.app
# Meant for a build machine: it sends keystrokes and replaces the clipboard.
set -uo pipefail
APP="$1"; HERE="$(cd "$(dirname "$0")/.." && pwd)"; OUT="$HERE/smoke"; mkdir -p "$OUT"
# The app stores folders with links followed, and temporary folders on a Mac are behind one.
LIB="$(cd "$(mktemp -d)" && pwd -P)"; mkdir "$LIB/shots"; DB="$LIB/lib/data/library.db"; BAD=0
export SELECTS_HOME="$LIB/lib" SELECTS_SHOTS="$LIB/shots"
BIN="$APP/Contents/MacOS/selects"
start() { "$BIN" "$@" >> "$OUT/menubar.log" 2>&1 & PID=$!; sleep 5; }
stop() { kill $PID; wait $PID 2>/dev/null; }
trap 'kill $PID 2>/dev/null' EXIT
# “Foreground” apps are in the Dock, “UIElement” apps aren't.
kind() { lsappinfo info -only ApplicationType "$(lsappinfo find pid=$PID)" | sed 's/.*="\(.*\)"/\1/'; }
front() { lsappinfo info -only name "$(lsappinfo front)" | sed 's/.*="\(.*\)"/\1/'; }
memory() { ps -axo rss=,command= | awk '/Selects.app|WebKit.WebContent/ && !/awk/ {s+=$1; n++} END {printf "%d MB in %d processes", s/1024, n}'; }
keys() { osascript -e "tell application \"System Events\" to $1"; }
windows() { osascript -e "tell application \"System Events\" to count windows of (first process whose unix id is $PID)"; }
expect() { # what, wanted, actual
  if [ "$2" = "$3" ]; then echo "ok    $1: $3"; else echo "WRONG $1: $3, expected $2"; BAD=1; fi
}
shots() { sqlite3 "$DB" "SELECT count(*) FROM shots"; }
prefs() { sqlite3 "$DB" "INSERT OR REPLACE INTO meta(key,value) VALUES('settings','{\"onboarded\":true,\"menuBarOnly\":$1,\"saveDir\":\"$LIB/shots\"}')"; }

start --hidden; stop
sqlite3 "$DB" "INSERT INTO folders(path,recursive,only_shots) VALUES('$LIB/shots',0,1)"
prefs true

start --hidden
expect "started hidden" UIElement "$(kind)"; expect "windows" 0 "$(windows)"; echo "      $(memory)"
screencapture -x "$OUT/menubar-1-hidden.png"
"$BIN" & sleep 4   # opening the app a second time
expect "opened" Foreground "$(kind)"; expect "windows" 1 "$(windows)"; expect "in front" Selects "$(front)"; echo "      $(memory)"
screencapture -x "$OUT/menubar-2-open.png"
keys 'keystroke "w" using command down'; sleep 3
expect "closed" UIElement "$(kind)"; expect "windows" 0 "$(windows)"; echo "      $(memory), in front: $(front)"
screencapture -x "$OUT/menubar-3-closed.png"
N=$(shots); keys 'key code 20 using {command down, option down}'; sleep 3
expect "captured while closed" $((N+1)) "$(shots)"; expect "after capturing" UIElement "$(kind)"
screencapture -x "$OUT/menubar-4-captured.png"; sleep 5
"$BIN" & sleep 4
expect "opened again" Foreground "$(kind)"; expect "windows" 1 "$(windows)"
keys 'keystroke "," using command down'; sleep 3
expect "with Settings" 2 "$(windows)"; screencapture -x "$OUT/menubar-5-settings.png"
keys 'keystroke "w" using command down'; sleep 3
expect "Settings closed, library open" Foreground "$(kind)"; expect "windows" 1 "$(windows)"
# Closing and opening in quick succession must end with a window and a Dock icon.
keys 'keystroke "w" using command down'; "$BIN" & sleep 4
expect "closed and opened quickly" Foreground "$(kind)"; expect "windows" 1 "$(windows)"
stop

prefs false
start; expect "setting off" Foreground "$(kind)"
keys 'keystroke "w" using command down'; sleep 3
expect "setting off, closed" Foreground "$(kind)"; echo "      $(memory)"
"$BIN" & sleep 4; expect "windows after reopening" 1 "$(windows)"
stop
start --hidden; expect "setting off, started hidden" Foreground "$(kind)"; expect "windows" 0 "$(windows)"
"$BIN" & sleep 4; expect "windows after opening" 1 "$(windows)"
cat "$OUT/menubar.log"
exit $BAD
