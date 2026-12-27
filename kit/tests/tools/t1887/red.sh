# T1887, a trial: the part once through behaviour.sh, then the check alone again and again.
set -u
if [ -z "${KIT_BUILT:-}" ]; then KIT_ADDON_FEATURES=test-hooks crates/node-host/build-addon.sh >/tmp/addon.log 2>&1 && cargo build --release -p vinput >>/tmp/addon.log 2>&1 || { tail -30 /tmp/addon.log; echo "FAIL build"; exit 1; }; fi
bash packages/components/test/behaviour.sh --only graphics-drivers
echo "part: exit $?"
eval "$(tests/lib/session.sh start 1)"
red=0
for i in $(seq 1 ${REPEATS:-10}); do python3 packages/components/test/graphics_drivers.py > /tmp/gd.log 2>&1; n=$?; [ $n = 0 ] || red=$((red+1)); echo "repeat $i: $n failed"; [ $i = 1 ] && cat /tmp/gd.log; done
tests/lib/session.sh stop
echo "COUNT: red in $red of ${REPEATS:-10}"
