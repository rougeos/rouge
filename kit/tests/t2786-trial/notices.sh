# T2786 trial. From kit/: the whole notices part N times; pictures are kept of a red run only.
set -e
[ -f target/addon/kit_node_host.node ] || bash crates/node-host/build-addon.sh >/tmp/addon.log 2>&1
bash packages/components/test/behaviour.sh --only notices 2>&1 | grep -E "^(PASS|FAIL|UNJUDGED)[^:]*stacked|^FAIL|^UNJUDGED|took" || true
eval "$(tests/lib/session.sh start 1)"
trap 'tests/lib/session.sh stop' EXIT
for i in $(seq 1 "$1"); do
  out=$KIT_JOB_FILES/run-$i
  mkdir -p "$out"
  SECONDS=0
  KIT_JOB_FILES=$out timeout 280 python3 ../desktop/apps/shell-notices/test/notices.py >/tmp/n.log 2>&1 || true
  echo "RUN $i ($SECONDS s): $(grep -c '^PASS' /tmp/n.log) pass; $(grep -E '^(FAIL|TRIAL)|stacked-accents' /tmp/n.log | cut -c1-900)"
  if ! grep -q '^FAIL' /tmp/n.log; then rm -rf "$out"; else cp /tmp/n.log "$out/log.txt"; fi
done
