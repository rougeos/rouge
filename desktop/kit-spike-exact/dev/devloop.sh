#!/usr/bin/env bash
# Start or stop Exact's dev loop (bun exact.mjs dev) for the demo, in the background.
set -uo pipefail
source ~/exact-spike/env.sh
case "${1:-start}" in
  start)
    cd ~/exact-spike/apps/${2:-demo}
    : > /tmp/exact-session/dev.log
    setsid timeout 3600 bun exact.mjs dev --no-interactive > /tmp/exact-session/dev.log 2>&1 < /dev/null &
    echo $! > /tmp/exact-session/dev.pid
    for i in $(seq 600); do grep -q -E 'plan ready|failed|error:' /tmp/exact-session/dev.log && break; sleep 1; done
    tail -3 /tmp/exact-session/dev.log ;;
  stop)
    [ -f /tmp/exact-session/dev.pid ] && kill -- -"$(cat /tmp/exact-session/dev.pid)" 2>/dev/null
    rm -f /tmp/exact-session/dev.pid ;;
esac
