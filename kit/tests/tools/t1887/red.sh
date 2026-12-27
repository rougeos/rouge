# T1887, a trial: the part once through behaviour.sh, then the check alone again and again.
set -u
bash packages/components/test/behaviour.sh --only graphics-drivers
echo "part: exit $?"
eval "$(tests/lib/session.sh start 1)"
red=0
for i in $(seq 1 ${REPEATS:-10}); do python3 packages/components/test/graphics_drivers.py > /tmp/gd.log 2>&1; n=$?; [ $n = 0 ] || red=$((red+1)); echo "repeat $i: $n failed"; [ $i = 1 ] && cat /tmp/gd.log; done
tests/lib/session.sh stop
echo "COUNT: red in $red of ${REPEATS:-10}"
