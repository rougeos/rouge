# T490, a trial: CPU time a frame while windows of the material scroll, the shadow on a box of its own and on the material's, at scale 1 and 2.
set -u; K=$PWD; bad=0
[ "${KIT_BUILT:-no}" = yes ] || crates/node-host/build-addon.sh > /tmp/b.log 2>&1 || { tail -20 /tmp/b.log; exit 1; }
(cd packages/components/test/app && timeout 120 node "$K/packages/cli/node/cli.mjs" build --entry shadowcost.tsx --css app.css --out dist/shadowcost.mjs) || exit 1
sed -e 's/"fade.mjs"/"shadowcost.mjs"/' -e 's/"fade" if lid == "fd-tall" else "no fade"/"shadow on a box of its own" if lid == "fd-tall" else "shadow on the material"/' -e 's/1200x900/1200x860/' tests/bench/scroll_fade.py > tests/bench/shadow_cost.py
for s in 1 2; do ( eval "$(tests/lib/session.sh start $s)"; echo "== scale $s"; timeout 200 python3 tests/bench/shadow_cost.py --rounds 14 ) || bad=1; done
exit $bad
