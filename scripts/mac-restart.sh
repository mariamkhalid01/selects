#!/bin/bash
# Checks the way out of a refused screen recording permission: Settings, Privacy, Reset and restart.
# Usage: scripts/mac-restart.sh Selects.app      For a build machine: it clicks and types.
set -uo pipefail
APP="$(cd "$1" && pwd -P)"; OUT="$(cd "$(dirname "$0")/.." && pwd)/smoke"; mkdir -p "$OUT"
pid() { pgrep -f "$APP/Contents/MacOS/selects" | head -1; }
se() { osascript -e "tell application \"System Events\" to tell process \"Selects\" to $1" 2>&1; }
# Clicks a point in the Settings window, measured from its top left corner.
cat > "$OUT/click.swift" <<'S'
import CoreGraphics
import Foundation
let a = CommandLine.arguments.dropFirst().compactMap(Double.init), p = CGPoint(x: a[0], y: a[1])
for kind in [CGEventType.mouseMoved, .leftMouseDown, .leftMouseUp] {
  CGEvent(mouseEventSource: nil, mouseType: kind, mouseCursorPosition: p, mouseButton: .left)?.post(tap: .cghidEventTap)
  usleep(80000)
}
S
swiftc -o "$OUT/click" "$OUT/click.swift"
press() { # name, x, y
  local at; at="$(se 'get position of window "Settings"' | tr -d ' ')"
  echo "pressing $1, window at $at"; "$OUT/click" $((${at%,*} + $2)) $((${at#*,} + $3))
}
# Opened by macOS rather than from this script, so the permission asked about is the app's own.
open "$APP"; sleep 6; OLD=$(pid); echo "first process: $OLD"
se 'set frontmost to true'; osascript -e 'tell application "System Events" to keystroke "," using command down'; sleep 3
press Privacy 403 51; sleep 2; screencapture -x "$OUT/restart-1-privacy.png"
press "Reset and restart" 543 400; sleep 7
NEW=$(pid); echo "second process: ${NEW:-none}"; screencapture -x "$OUT/restart-2-after.png"
kill -0 "$OLD" 2>/dev/null && { echo "WRONG the first process is still running"; exit 1; }
[ -n "$NEW" ] && [ "$NEW" != "$OLD" ] && { echo "ok    reset and restarted"; kill "$NEW"; exit 0; }
echo "WRONG Selects didn't come back"; exit 1
