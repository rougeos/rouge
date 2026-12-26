#!/bin/bash
# Lab tool (task T274): how smooth the desktop stays under load, and which
# lever of the base system helps. On the machine a window is dragged in a
# circle and the launcher is opened again and again, under one load at a time
# (none, every core busy, many short processes, large writes, small synced
# writes, memory held at a limit, joined pairs), as shipped and with one lever
# switched on at run time (a shorter slice or SCHED_RR for the compositor's
# drawing thread, preempt=full, memory.low for the session, BFQ, io.cost).
#
#   lab/smooth.sh [-n NAME] [OPTIONS]
#
#   --loads a,b     none cpu build bigwrite smallwrite memory, joined with +
#                   (default: each, and cpu+bigwrite)
#   --levers a,b    slice rt memlow, and by name only preempt bfq iocost; or
#                   none. Each runs only under the loads it can matter for
#   --all-pairs     every chosen lever under every chosen load
#   --seconds N     how long the window is dragged (8)
#   --openings N    launcher openings per window of measurement (4)
#   --slice-us N    the short slice (300)    --rt-bound-ms N  RR's bound (500)
#   --margin-mib N  memory left free by the memory load's limit (256)
#   --keep-cpus 0,1 only these processors stay online for the run, the rest
#                   come back after it
#   --user NAME     whose session (the running one, else dev)
#
# Printed: one line per load and lever, `row key=value ...`, with frames a
# second, refreshes missed, the longest gap, the median, 99th percentile and
# longest wait of the drawing thread from wake to running (ms, from the
# kernel's sched trace points; wait_ok says whether the 99th is within
# 0.5 ms), how often it was preempted, how busy
# it was and how many processors the loads got (load_cores), and the launcher's key-to-screen time.
# A row that did not measure what it says (load not at work, lever not in
# force, window not moving) has valid=no and why=, and the exit status is 1.
# Frames alone, with nothing changed: lab/smooth.sh --levers none [--loads none].
#
# lab/smooth.sh --longest [--sleep] [--cold] [--restart-session] is the other
# measurement: the drawing thread alone through a session's start (the dev
# account's session is ended and started again; another's only with
# --restart-session), a scale change, a switch away to terminal 1 and back, a
# picture of the screen, five apps opened, a window with a blur dragged fast and
# an opaque one dragged over it, and with --sleep a sleep of about 12 s woken by the
# clock. For each:
# the most processor time it had without sleeping (stretch_ms) and the largest
# part of any second it ran (share_1s_pct). Then a silent stream is played and
# the audio services' data threads are read: real time or not. About 2 minutes.
# --cold ends the session first and moves the graphics card's compiled programs
# (config/cache/nvidia, mesa_shader_cache*) aside, so that the start is a first
# one; they are put back at the end. Each row has realtime=, what the
# compositor's `info` says of its drawing thread ("unknown" until it says it).
#
# Needs: the machine running our TEST image, reachable with lab/ssh.sh (from a
# git worktree, link build/lab to the main checkout's). Takes about six
# minutes as it is. Do not use the machine meanwhile: the script moves
# a pointer and types. LAB_HOST, LAB_SSH_PORT, LAB_SSH_KEY and
# LAB_KNOWN_HOSTS point it at a VM (rehearsal; a VM's frame figures mean
# nothing).
#
# It leaves nothing on the machine: every change is journalled before it is
# made and undone after each row, at the end of the run, when the run is
# stopped or killed, and by this script's own exit. Changed only at run time:
# nothing survives a restart. Scratch files (at most 3 GiB) go in the
# session user's folder and are removed; a session it had to start is ended.
# Results: build/lab/results/smooth-NAME-TIME/ (summary.txt, results.json).
# Figures of real hardware stay under build/.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
ssh() { "$root/lab/ssh.sh" "$@"; }
name=run
if [ "${1:-}" = -n ]; then name=$2; shift 2; fi
case "${1:-}" in -h | --help) sed -n '2,/^set -euo/p' "$0" | sed '$d' | sed 's/^# \{0,1\}//'; exit 0 ;; esac
args=""
for a in "$@"; do
  case "$a" in *[!A-Za-z0-9_+,.-]*) echo "lab/smooth.sh: odd argument: $a" >&2; exit 2 ;; esac
  args="$args $a"
done

ssh true || { echo "lab/smooth.sh: the machine does not answer over SSH" >&2; exit 1; }
ssh '! systemctl is-active -q rouge-lab-smooth.service && [ ! -s /run/smooth/undo.jsonl ]' ||
  { echo "lab/smooth.sh: a run is on, or one left changes: lab/ssh.sh python3 -I /run/smooth/smooth.py restore" >&2; exit 1; }
out="$root/build/lab/results/smooth-$name-$(date +%Y%m%d-%H%M%S)"
mkdir -p "$out"

cleanup() {
  ssh 'systemctl stop rouge-lab-smooth.service 2>/dev/null
       [ ! -f /run/smooth/smooth.py ] || python3 -I /run/smooth/smooth.py restore && rm -rf /run/smooth' ||
    echo "lab/smooth.sh: NOT CLEANED UP (/run/smooth on the machine; a restart undoes every change)" >&2
}
trap cleanup EXIT
trap 'exit 130' INT TERM HUP

ssh 'mkdir -p -m 755 /run/smooth && cat > /run/smooth/smooth.py && chmod 644 /run/smooth/smooth.py' < "$root/lab/smooth-guest.py"
rc=0
# In a unit of its own: it has an end, and what it changed is undone even if it is killed.
ssh "systemd-run --quiet --wait --pipe --collect --unit=rouge-lab-smooth -p RuntimeMaxSec=900 \
  -p 'ExecStopPost=/usr/bin/python3 -I /run/smooth/smooth.py restore' \
  /usr/bin/python3 -I -u /run/smooth/smooth.py run $args" 2>&1 | tee "$out/summary.txt" || rc=$?
ssh 'cat /run/smooth/results.json' > "$out/results.json" 2>/dev/null || { rm -f "$out/results.json"; rc=1; }
echo "results: $out"
exit "$rc"
