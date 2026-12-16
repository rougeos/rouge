#!/usr/bin/env bash
# Inside the Linux machine, in a session from the React proof's dev/session.sh (source its env):
# interleaved rounds of the React proof's own dev/bench.py, Rune host then ownhost, same bundle,
# CPU painter. Only the addon differs (RUNE_REACT_ADDON).
#   dev/interleaved.sh [ROUNDS] [TESTS]
set -uo pipefail
rounds=${1:-2}
tests=${2:-startup,memory,interact,click,typing,idle}
rr=${RR:-$HOME/rr-spike}
out=${OUT:-$HOME/own-host/results/il}
mkdir -p "$out"
cd "$rr"
for r in $(seq "$rounds"); do
  for host in rune own; do
    case $host in
      own) addon=$HOME/own-host/ownhost.node ;;
      rune) addon=$rr/rune_react_host.node ;;
    esac
    RUNE_REACT_ADDON=$addon timeout 600 python3 dev/bench.py --runtime node --painter cpu --tests "$tests" --repeat 5 \
      --out "$out/$host-r$r.json" >/dev/null 2>"$out/$host-r$r.log"
    echo "round $r $host done"
  done
done
