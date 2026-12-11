#!/usr/bin/env bash
# Guest, spec 09 step 3: snapshot deletion cost, with quotas off, simple quotas, full qgroups.
# Each round: take 50 snapshots (with churn between them), then delete 50 at once while fio
# writes 4 KB random blocks; then take 50 more and delete them paced (1 every 2 s, scaled
# down from 1 per 10 s). Reports the deletion command time, the time until the cleaner is
# done (btrfs subvolume sync), and fio's worst 100 ms window.
#   07-delete.sh FSROOT USERSV
set -uo pipefail
FSROOT=$1; USERSV=$2; H=$FSROOT/history-del; mkdir -p $H
OUT=/opt/proof/results; exec > >(tee -a "$OUT/07-delete.log") 2>&1
now() { date +%s.%N; }
bc() { python3 -c "import sys; print(round(eval(sys.stdin.read()),3))"; }
take50() {
  local times=""
  for i in $(seq 50); do
    python3 /opt/proof/snapfill.py churn "$USERSV/bench" 0.002 8
    local t0=$(now); btrfs subvolume snapshot -r $USERSV $H/d$i >/dev/null; times+="$(echo "$(now)-$t0"|bc) "
  done
  echo "create 50 ($1): $(echo $times | tr ' ' '\n' | sort -n | awk '{a[NR]=$1} END {printf "p50=%.3f p99=%.3f max=%.3f", a[int(NR/2)+1], a[(int(NR*0.99)+1>NR)?NR:int(NR*0.99)+1], a[NR]}')"
}
fio_bg() {
  rm -f $USERSV/fio.dat /tmp/fdel*
  fio --name=w --filename=$USERSV/fio.dat --size=1G --rw=randwrite --bs=4k --ioengine=psync \
      --time_based --runtime=$1 --write_lat_log=/tmp/fdel --log_avg_msec=100 --log_max_value=1 \
      --output-format=json --output=/tmp/fdel.json >/dev/null 2>&1 &
  FP=$!
}
fio_report() {
  wait $FP
  python3 -c "
import json; w=json.load(open('/tmp/fdel.json'))['jobs'][0]['write']
lat=[int(l.split(',')[1])/1e6 for l in open('/tmp/fdel_clat.1.log')]
print(f'  fio iops={w[\"iops\"]:.0f} worst 100ms-window max={max(lat):.1f} ms, windows>500ms={sum(1 for v in lat if v>500)}/{len(lat)}')"
  rm -f $USERSV/fio.dat
}
round() {
  local mode=$1
  echo "=== $mode $(date -u +%T)"
  take50 $mode
  sync; fio_bg 60; sleep 5
  local t0=$(now); btrfs subvolume delete $H/d* >/dev/null; local t1=$(now)
  btrfs subvolume sync $FSROOT >/dev/null; local t2=$(now)
  echo "delete 50 at once: command $(echo "$t1-$t0"|bc) s, cleaner done after $(echo "$t2-$t0"|bc) s"
  fio_report
  take50 $mode
  sync; fio_bg 120; sleep 5
  t0=$(now)
  for i in $(seq 50); do btrfs subvolume delete $H/d$i >/dev/null; sleep 2; done
  btrfs subvolume sync $FSROOT >/dev/null; t2=$(now)
  echo "delete 50 paced (1 per 2 s): all cleaned after $(echo "$t2-$t0"|bc) s"
  fio_report
}
btrfs quota disable $FSROOT 2>/dev/null
round "quotas-off"
btrfs quota enable --simple $FSROOT && round "simple-quotas"
btrfs quota disable $FSROOT
t0=$(now); btrfs quota enable $FSROOT; btrfs quota rescan -w $FSROOT >/dev/null; echo "full qgroups enable+rescan: $(echo "$(now)-$t0"|bc) s"
round "full-qgroups"
btrfs quota disable $FSROOT
rmdir $H
