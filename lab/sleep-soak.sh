#!/bin/bash
# Lab tool: a sleep soak on the lab machine (spec 22, Q140). Runs N cycles
# of suspend-to-idle, each S seconds long and ended by the clock alarm
# (`rtcwake -m freeze`), and records each cycle. It stops at the first cycle
# the machine does not come back from, reports what it can see from outside
# (power at the plug, ping) and does NOTHING to recover the machine: no
# power cut, no key press, no wake packet. Getting the machine back is a
# separate, deliberate step (lab/README.md, "Working unattended").
#
#   lab/sleep-soak.sh [-n CYCLES] [-s SECONDS] [-m MARGIN] [NAME]
#
#   -n  number of cycles (default 12, about five minutes: the lab machine's
#       time is shared and a run stays under ten minutes, lab/README.md)
#   -s  seconds asleep per cycle, the clock alarm's delay (default 20)
#   -m  seconds allowed, beyond -s, for a cycle to come back before it
#       counts as a hang (default 90; the suspend watchdog panics after
#       60 s and the TEST image restarts 10 s after a panic, so a stuck
#       device shows as a restart well inside it)
#   NAME  a word for the results file (default soak)
#
# Per cycle it records: the wall time of the sleep (measured on the
# machine), the platform's low-power residency gained
# (/sys/devices/system/cpu/cpuidle/low_power_idle_system_residency_us),
# suspend_stats (success, fail, last failed device and step, last_hw_sleep
# where the kernel has it), the plug's readings taken while it slept, and
# the kernel's warnings and errors logged during the cycle.
#
# Needs: the machine running our TEST image, reachable with lab/ssh.sh
# (build/lab/host; run `lab/ssh.sh bootstrap` after a boot), and the plug
# answering (lab/plug.sh). Results: build/lab/results/sleep-NAME-TIME.txt.
# On a Mac, the Mac is held awake for the run (caffeinate): the plug tool
# stops answering while the Mac sleeps (lab/README.md).
set -eu
root="$(cd "$(dirname "$0")/.." && pwd)"
cycles=12 secs=20 margin=90
while getopts n:s:m: o; do
  case "$o" in
    n) cycles=$OPTARG ;; s) secs=$OPTARG ;; m) margin=$OPTARG ;;
    *) sed -n '2,/^set -eu/p' "$0" | sed '$d'; exit 2 ;;
  esac
done
shift $((OPTIND - 1))
name="${1:-soak}"
ssh() { "$root/lab/ssh.sh" "$@"; }
plug() { "$root/lab/plug.sh" "$@"; }
host="${LAB_HOST:-$(cat "$root/build/lab/host")}"
mkdir -p "$root/build/lab/results"
out="$root/build/lab/results/sleep-${name}-$(date +%Y%m%d-%H%M%S).txt"
log() { echo "$*" | tee -a "$out"; }
pings() { ping -c1 -t2 "$host" >/dev/null 2>&1 && echo up || echo down; }

if [ "$(uname)" = Darwin ]; then caffeinate -i -s -w $$ & fi

# Before anything: the plug must answer, since it is the way back after a
# hang (lab/README.md), and the machine must answer over SSH.
w=$(plug watts 2>/dev/null || true)
[ -n "$w" ] || { echo "the plug does not answer (lab/plug.sh watts); not starting" >&2; exit 1; }
ssh true || { echo "no SSH to the machine (lab/ssh.sh bootstrap?); not starting" >&2; exit 1; }

log "== sleep soak: ${cycles} cycles of s2idle, ${secs} s each, clock alarm, margin ${margin} s ($(date -u +%Y-%m-%dT%H:%M:%SZ))"
log "plug before: ${w} W"
ssh bash -s <<'REMOTE' | tee -a "$out"
echo "image: $(. /usr/lib/os-release; echo "$PRETTY_NAME")"
echo "kernel: $(uname -r); uptime: $(cut -d' ' -f1 /proc/uptime) s; boot: $(cat /proc/sys/kernel/random/boot_id)"
echo "cmdline: $(cat /proc/cmdline)"
echo "mem_sleep: $(cat /sys/power/mem_sleep)"
echo "suspend watchdog: enabled=$(cat /sys/module/pm/parameters/dpm_watchdog_enabled 2>/dev/null || echo absent)" \
     "timeout=$(cat /proc/sys/kernel/dpm_watchdog_timeout_secs 2>/dev/null || echo -) s" \
     "warning=$(cat /proc/sys/kernel/dpm_watchdog_warning_timeout_secs 2>/dev/null || echo -) s" \
     "panic=$(cat /proc/sys/kernel/panic) s"
echo "pstore: backend=$(cat /sys/module/pstore/parameters/backend 2>/dev/null || echo none); records now: $(ls /sys/fs/pstore 2>/dev/null | grep -c .)"
echo "crash logs kept: $(ls /var/lib/rouge/area/crash 2>/dev/null | tr '\n' ' ')"
echo "journal boots kept: $(journalctl --list-boots --no-pager 2>/dev/null | grep -c .)"
echo "SMBus SPD write protection: $(journalctl -k -b --no-pager | grep -m1 -o 'SPD Write Disable is set' || echo 'not reported')"
REMOTE

log "cycle wall_s residency_gain_us success fail last_failed hw_sleep_us rc watts_while_asleep"
residency=/sys/devices/system/cpu/cpuidle/low_power_idle_system_residency_us
stats='r=$(cat '"$residency"' 2>/dev/null || echo 0); s=/sys/power/suspend_stats; echo "$r $(cat $s/success) $(cat $s/fail) $(cat $s/last_failed_dev 2>/dev/null | head -1 | tr -d " " ):$(cat $s/last_failed_step 2>/dev/null | head -1 | tr -d " ") $(cat $s/last_hw_sleep 2>/dev/null || echo -)"'
# One cycle, run on the machine: rtcwake's exit code and the wall time.
ssh 'mkdir -p /run/soak && cat > /run/soak/cycle.sh' <<'CYCLE'
i=$1 secs=$2
a=$(date +%s.%N)
rtcwake -m freeze -s "$secs" > "/run/soak/$i.out" 2>&1
rc=$?
b=$(date +%s.%N)
echo "$rc $(awk -v a="$a" -v b="$b" 'BEGIN { printf "%.2f", b - a }')" > "/run/soak/$i.rc.tmp"
mv "/run/soak/$i.rc.tmp" "/run/soak/$i.rc"
CYCLE
errors=0
for i in $(seq 1 "$cycles"); do
  before=$(ssh "$stats")
  # Detached from the SSH session, which does not survive the network
  # card's suspend. The journal is written to disk first, so a hang leaves
  # the run's log readable at the next boot (journalctl -b -1).
  t0=$(ssh "rm -f /run/soak/$i.*; journalctl --sync; date +%s; systemd-run -q --collect --unit=rouge-soak-$i /bin/sh /run/soak/cycle.sh $i $secs")
  start=$(date +%s)
  watts=() back=""
  while [ $(( $(date +%s) - start )) -lt $(( secs + margin )) ]; do
    watts+=("$(plug watts 2>/dev/null || echo ?)")
    if [ $(( $(date +%s) - start )) -ge "$secs" ] && [ "$(pings)" = up ]; then
      back=$(ssh "cat /run/soak/$i.rc 2>/dev/null" 2>/dev/null || true)
      [ -n "$back" ] && break
    fi
    sleep 3
  done
  if [ -z "$back" ]; then
    log "cycle $i: NOT BACK after $(( $(date +%s) - start )) s (sleep requested at machine time $t0)"
    log "plug readings during the cycle (W): ${watts[*]}"
    for k in 1 2 3 4 5; do log "after: plug $(plug watts 2>/dev/null || echo ?) W, ping $(pings)"; sleep 10; done
    log "STOPPED at cycle $i of $cycles. Nothing was done to recover the machine."
    log "Next, by hand: if it restarts by itself (suspend watchdog, panic=10), read /var/lib/rouge/area/crash/ and journalctl -b -1; otherwise follow lab/README.md to get it back, then read the same."
    exit 1
  fi
  after=$(ssh "$stats")
  read -r rc wall <<<"$back"
  read -r r0 s0 f0 _ _ <<<"$before"
  read -r r1 s1 f1 last hw <<<"$after"
  log "$i ${wall} $(( r1 - r0 )) $s1 $f1 $last $hw rc=$rc ${watts[*]}"
  kern=$(ssh "journalctl -k --since @$t0 -o short-monotonic --no-pager | grep -iE 'error|fail|timeout|warn|DPM|BUG|Oops|call trace' | grep -v 'rtcwake' | head -20" || true)
  if [ -n "$kern" ]; then
    errors=$((errors + 1))
    echo "$kern" | sed "s/^/  cycle $i kernel: /" | tee -a "$out"
  fi
  [ "$rc" = 0 ] && [ $(( s1 - s0 )) = 1 ] && [ "$f1" = "$f0" ] || log "  cycle $i: rtcwake rc=$rc, success +$(( s1 - s0 )), fail +$(( f1 - f0 ))"
  sleep 5
done
log "== done: ${cycles} cycles came back; ${errors} with kernel warnings or errors ($(date -u +%Y-%m-%dT%H:%M:%SZ))"
