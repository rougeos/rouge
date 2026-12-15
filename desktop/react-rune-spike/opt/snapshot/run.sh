#!/bin/sh
# Starts the app from Node's start-up snapshot (opt/snapshot). Takes the launcher's arguments
# (--bundle is ignored: the app is in the snapshot) and hands size and Rune's flags over in the
# environment, because Node reads every argument after --snapshot-blob as its own option.
#   opt/snapshot/run.sh [--size WxH] [-- rune flags...]
root=$(cd "$(dirname "$0")/../.." && pwd)
size=1000x760
while [ $# -gt 0 ]; do
  case $1 in
    --size) size=$2; shift 2 ;;
    --bundle) shift 2 ;;
    --) shift; break ;;
    *) shift ;;
  esac
done
export RR_SIZE=$size RR_RUNE_ARGS="$*"
export RUNE_REACT_ADDON=${RUNE_REACT_ADDON:-$root/addons/anythread.node}
exec "${RR_NODE:-/opt/node-v26.15.0/bin/node}" --snapshot-blob "$root/dist-opt/snap.blob"
