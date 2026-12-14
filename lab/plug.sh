#!/bin/bash
# Lab helper: the test machine's smart plug (Tapo P110M). Reads PLUG_HOST,
# PLUG_USER and PLUG_PASS from the repo's gitignored .env; prints none of them.
# Runs python-kasa inside the OrbStack build machine (nothing on the Mac).
set -eu
root="$(cd "$(dirname "$0")/.." && pwd)"
set -a; . "$root/.env"; set +a
k() { printf '%s\n%s\n%s\n' "$PLUG_HOST" "$PLUG_USER" "$PLUG_PASS" | orbctl run -m rouge-base bash -c 'read -r H; read -r U; read -r P; timeout 60 ~/lab-venv-tpap/bin/kasa --host "$H" --username "$U" --password "$P" "$@" 2>&1' _ "$@"; }
case "${1:-}" in
  state) k state | grep -E '^(Device state|Current consumption|On since)' ;;
  watts) k state | sed -nE 's/^Current consumption.*: ([0-9.]+) W.*/\1/p' ;;
  on|off) k "$1" | tail -1 ;;
  cycle) k off | tail -1; sleep "${2:-10}"; k on | tail -1 ;;
  *) echo "usage: plug.sh state | watts | on | off | cycle [seconds off]"; exit 2 ;;
esac
