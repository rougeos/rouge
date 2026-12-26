#!/bin/sh
# The memory of the desktop that is running on this machine (T323, T809): one command, under a minute,
# reading only. Signed in, with no app open, a minute after the desktop started:
#
#   sh shell_memory_lab.sh              as the session's user, or as root
#
# with shell_memory_report.mjs beside it. It writes shell-memory-LABEL.json and shell-memory-LABEL.txt
# in the current folder, and prints the second.
#
# Not at the first start after an update: a graphics driver that has to compile our shaders keeps
# what it used for that until the process ends (T809). Start the session once more and read that one.
#
#   -l LABEL   what the files are named after and headed with: the image's version, which the image itself
#              does not tell a program (default: the date and time)
#   -o DIR     where they go
#   -n N       readings, 5 s apart; the one in the middle is told (default 3)
#   -p PID     the compositor to read, where several run (tests/bench/shell_memory.py)
#
# It copies the kernel's own account of each process (/proc/PID/smaps) with no Node running, then
# has Node add it up: a reader in Node would share Node's pages with what it reads, and each program's
# share of them would come out smaller, most of all where there is only one. It starts nothing else,
# touches no process and uses no network. It stops by itself after two minutes.
set -eu
[ -n "${SHELL_MEMORY_LIMITED:-}" ] || exec env SHELL_MEMORY_LIMITED=1 timeout -k 5 120 sh "$0" "$@"

here=$(cd "$(dirname "$0")" && pwd)
label=; out=.; readings=3; pid=
while getopts l:o:n:p: o; do
  case $o in l) label=$OPTARG ;; o) out=$OPTARG ;; n) readings=$OPTARG ;; p) pid=$OPTARG ;; *) exit 2 ;; esac
done
label=$(printf %s "${label:-$(date +%Y%m%d-%H%M%S)}" | tr -c 'A-Za-z0-9._-' '-')

# A field of /proc/PID/status, its first word.
field() { while read -r k v _; do [ "$k" != "$2:" ] || { echo "$v"; return; }; done <"/proc/$1/status"; }

if [ -z "$pid" ]; then
  # The kernel keeps 15 letters of a name.
  for p in /proc/[0-9]*; do
    p=${p#/proc/}
    [ "$(field "$p" Name 2>/dev/null)" != rouge-composito ] || pid="$pid $p"
  done
  set -- $pid
  [ $# -eq 1 ] || { echo "$# compositors run here ($*); name one with -p" >&2; exit 1; }
  pid=$1
fi
uid=$(field "$pid" Uid)

work=$(mktemp -d "${TMPDIR:-/tmp}/shell-memory-XXXXXX")
trap 'rm -rf "${work:?}"' EXIT
trap 'exit 1' INT TERM HUP
i=0
while [ "$i" -lt "$readings" ]; do
  [ "$i" -eq 0 ] || sleep 5
  i=$((i + 1))
  mkdir "$work/$i"
  for p in /proc/[0-9]*; do
    p=${p#/proc/}
    [ "$(field "$p" Uid 2>/dev/null)" = "$uid" ] || continue
    for f in stat status cmdline smaps; do cat "/proc/$p/$f" >"$work/$i/$p.$f" 2>/dev/null || true; done
  done
  # The card's own memory, by process, where Nvidia's tool is.
  nvidia-smi pmon -c 1 -s m >"$work/$i/card" 2>/dev/null || true
done
cat /proc/uptime >"$work/uptime"
node "$here/shell_memory_report.mjs" "$work" "$pid" "$label" "$out/shell-memory-$label"
