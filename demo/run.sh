#!/bin/bash
# A disposable library with demo content, for looking at the interface without a Mac.
#   demo/run.sh start    then open http://localhost:1420
#   demo/run.sh stop
# Every start uses a new temporary folder, so nothing ever needs deleting.
set -e
cd "$(dirname "$0")/.."
mkdir -p .dev/images
case "$1" in
  start)
    LIB="$(mktemp -d)"; mkdir "$LIB/shots"
    cargo build -q -p selects-devserver
    target/debug/selects-devserver "$LIB/home" "$LIB/shots" > .dev/engine.log 2>&1 & echo $! > .dev/engine.pid
    npx vite > .dev/vite.log 2>&1 & echo $! > .dev/vite.pid
    for _ in $(seq 50); do curl -s -o /dev/null http://127.0.0.1:1421/api/events && break; sleep .1; done
    curl -s http://127.0.0.1:1421 -d "{\"cmd\":\"add_folder\",\"args\":{\"path\":\"$LIB/shots\",\"onlyShots\":true}}" > /dev/null
    node demo/seed.mjs .dev/images
    echo "Library: $LIB"
    ;;
  stop) for p in engine vite; do [ -f ".dev/$p.pid" ] && kill "$(cat ".dev/$p.pid")" 2>/dev/null || true; done ;;
esac
