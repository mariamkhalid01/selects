#!/bin/bash
# Checks the way out of a refused screen recording permission: Settings, Privacy, Reset and restart.
# Usage: scripts/mac-restart.sh Selects.app      For a build machine: it clicks and types.
set -uo pipefail
APP="$(cd "$1" && pwd -P)"; OUT="$(cd "$(dirname "$0")/.." && pwd)/smoke"; mkdir -p "$OUT"
pid() { pgrep -f "$APP/Contents/MacOS/selects" | head -1; }
se() { osascript -e "tell application \"System Events\" to tell process \"Selects\" to $1" 2>&1; }
# Presses a button or tab in the Settings page by its name.
press() { osascript - "$1" <<'S'
on run argv
  tell application "System Events" to tell process "Selects"
    repeat with e in (entire contents of window "Settings")
      try
        if role of e is in {"AXButton", "AXRadioButton"} and ((name of e as text) is item 1 of argv or (description of e as text) is item 1 of argv) then
          perform action "AXPress" of e
          return "pressed " & item 1 of argv
        end if
      end try
    end repeat
  end tell
  return "no button called " & item 1 of argv
end run
S
}
# Opened by macOS rather than from this script, so the permission asked about is the app's own.
open "$APP"; sleep 6; OLD=$(pid); echo "first process: $OLD"
se 'set frontmost to true'; osascript -e 'tell application "System Events" to keystroke "," using command down'; sleep 3
press Privacy; sleep 1; screencapture -x "$OUT/restart-1-privacy.png"
press "Reset and restart"; sleep 7
NEW=$(pid); echo "second process: ${NEW:-none}"; screencapture -x "$OUT/restart-2-after.png"
kill -0 "$OLD" 2>/dev/null && { echo "WRONG the first process is still running"; exit 1; }
[ -n "$NEW" ] && [ "$NEW" != "$OLD" ] && { echo "ok    reset and restarted"; kill "$NEW"; exit 0; }
echo "WRONG Selects didn't come back"; exit 1
