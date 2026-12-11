#!/usr/bin/env bash
# Guest, step 7 / spec 09 steps 1-3: snapshot creation, count, deletion, free space.
# Run as root with the user's home active. Arguments:
#   $1 FSROOT  the btrfs top level (subvolid=5) of the user's LUKS image, mounted by root
#   $2 USERSV  the user/ subvolume (e.g. /home/alice/user)
#   $3 LEVELS  checkpoints, e.g. "0 50 200 500 1000"
# Snapshots go to $FSROOT/history (outside the home directory, never mounted in the session).
# Quotas off. Results: /opt/proof/results/07-*.tsv and 07-snapbench.log
set -uo pipefail
FSROOT=$1; USERSV=$2; LEVELS=${3:-"0 50 200 500 1000"}
OUT=/opt/proof/results; mkdir -p "$OUT"; exec > >(tee -a "$OUT/07-snapbench.log") 2>&1
H=$FSROOT/history; mkdir -p "$H"
P=/opt/proof
now() { date +%s.%N; }

sub() { awk -v a="$1" -v b="$2" 'BEGIN {printf "%.3f", a - b}'; }
snap() {  # take one read-only snapshot, print seconds (runs in a subshell: name from a counter file)
  local t0 t1 k; k=$(cat "$H/.count" 2>/dev/null || echo 0); t0=$(now)
  btrfs subvolume snapshot -r "$USERSV" "$H/s$(printf %05d "$k")" >/dev/null
  t1=$(now); echo $((k + 1)) > "$H/.count"; sub "$t1" "$t0"
}

pct() { sort -n | awk '{a[NR]=$1} END {i=int(NR*0.5)+1; if (i>NR) i=NR; j=int(NR*0.99)+1; if (j>NR) j=NR; printf "p50=%.3f p99=%.3f max=%.3f n=%d", a[i], a[j], a[NR], NR}'; }
count() { cat "$H/.count" 2>/dev/null || echo 0; }

measure() {
  local L=$1
  echo "=== level $L (actual snapshots: $(count)) $(date -u +%T)"
  sync
  # a) idle creation
  local idle=""; for i in $(seq 10); do idle+="$(snap)"$'\n'; sleep 0.5; done
  echo "idle create: $(printf %s "$idle" | grep . | pct)"
  # b) creation under buffered 4 KB random writes; fio max latency per 100 ms window
  rm -f "$USERSV/fio.dat" /tmp/fio_lat*
  fio --name=w --filename="$USERSV/fio.dat" --size=1G --rw=randwrite --bs=4k \
      --ioengine=psync --time_based --runtime=40 --write_lat_log=/tmp/fio --log_avg_msec=100 \
      --log_max_value=1 --output-format=json --output=/tmp/fio.json >/dev/null 2>&1 &
  local fpid=$!; sleep 8
  local loaded="" marks=""
  for i in $(seq 10); do marks+="$(now) "; loaded+="$(snap)"$'\n'; sleep 2; done
  wait $fpid
  echo "loaded create: $(printf %s "$loaded" | grep . | pct)"
  python3 - "$marks" <<'EOF'
import json, sys, glob
j = json.load(open("/tmp/fio.json")); w = j["jobs"][0]["write"]
print(f"fio: iops={w['iops']:.0f} clat_p99_ms={w['clat_ns']['percentile'].get('99.000000',0)/1e6:.2f} "
      f"clat_max_ms={w['clat_ns']['max']/1e6:.1f}")
lat = [l.split(",") for l in open(glob.glob("/tmp/fio_clat.1.log")[0])]
lat = [(int(a)/1000.0, int(b)/1e6) for a, b, *_ in lat]   # (s since start, max ms in window)
print(f"fio window max-latency overall: max={max(v for _,v in lat):.1f} ms, "
      f"windows over 500 ms: {sum(1 for _,v in lat if v>500)} of {len(lat)}")
EOF
  rm -f "$USERSV/fio.dat"
  # c) ordinary file operations
  local d="$USERSV/ops.$$"; mkdir -p "$d"
  local t0=$(now); python3 -c "
import os,sys
for i in range(10000): open(f'$d/x{i}','wb').write(b'y'*4096)"; sync; local t1=$(now)
  find "$USERSV" -type f | wc -l >/dev/null; local t2=$(now)
  rm -rf "$d"; sync; local t3=$(now)
  echo "ops: create10k+sync=$(sub $t1 $t0)s find=$(sub $t2 $t1)s rm10k+sync=$(sub $t3 $t2)s"
  echo "space: $(df -B1M --output=used,avail "$USERSV" | tail -1) (MiB used, avail)"
  printf "%s\t%s\n" "$L" "$(printf %s "$idle$loaded" | grep . | tr '\n' ' ')" >> "$OUT/07-create-times.tsv"
}

for L in $LEVELS; do
  while [ "$(count)" -lt "$L" ]; do
    python3 $P/snapfill.py churn "$USERSV/bench" 0.002 8   # 0.2% of small files, 2 photos, 8 MB of the big file
    snap >/dev/null
  done
  measure "$L"
done
