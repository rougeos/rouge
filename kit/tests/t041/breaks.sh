# T041, a trial: the check on the drawn pixels must fail on each of five breaks, and on what each one breaks.
set -u
bad=0; R=crates/core/src/icon_fit.rs; cp $R /tmp/icon_fit.rs; I=crates/backend-rune/src/icons.rs; cp $I /tmp/icons.rs
try() {
  [ -z "${ONLY_BREAK:-}" ] || [ "$4" = "$ONLY_BREAK" ] || return 0
  local name=$1 painter=$2 rule=$3 want=$4 icons=${5:-} s=$SECONDS; echo "== $name"
  cp /tmp/icon_fit.rs $R; [ -z "$rule" ] || { sed -i "$rule" $R; git diff -U0 -- $R | grep '^[+-] '; }
  cp /tmp/icons.rs $I; [ -z "$icons" ] || { sed -i "$icons" $I; git diff -U0 -- $I | grep '^[+-]'; }
  bash tests/t041/patched.sh /tmp/broken.node "$painter" > /tmp/b.log 2>&1 || { cat /tmp/b.log; bad=1; return; }; grep 'with a break' /tmp/b.log
  local failed=0
  for scale in 1 2; do
    for w in fit plain; do KIT_ADDON=/tmp/broken.node KIT_ICON_FIT=$([ $w = fit ] && echo 16 || echo 0) timeout 300 node packages/canvas/node/cli.mjs snapshot packages/components --only "Icons at whole pixels" --scale $scale --out /tmp/$w > /tmp/s.log 2>&1 || { tail -5 /tmp/s.log; bad=1; }; done
    node packages/components/test/icon-fit.mjs /tmp/fit /tmp/plain $scale > /tmp/c.log 2>&1; echo "scale $scale: exit $?, $(grep -c ^PASS /tmp/c.log) pass, $(grep -c ^FAIL /tmp/c.log) fail"; grep ^FAIL /tmp/c.log | cut -c1-150 | head -5
    failed=$((failed + $(grep -c "^FAIL icon-fit.$want" /tmp/c.log)))
  done
  [ $failed -gt 0 ] || { echo "NOT SEEN: no icon-fit.$want failed"; bad=1; }; echo "$((SECONDS - s)) s"
}
try "none" "" "" "nothing" ; bad=0
try "the fit at every scale" 's/s == 1\.0 \&\& !rotating/!rotating/' "" as-before
try "stems on pixel edges, not their strokes" "" 's/== 1\.0 { 0\.5 } else { 0\.0 }/== 1.0 { 0.0 } else { 0.0 }/' whole
try "the center line placed as any other stem" "" 's/^const CENTER: f64 = 0\.1;/const CENTER: f64 = -1.0;/' centered
try "icons past 16 px fitted too" "" 's/^const LARGEST: f32 = 16.0;/const LARGEST: f32 = 256.0;/' larger
try "a pixel's stroke drawn as a hairline" "" "" dots 's/^const ONE_PIXEL: f64 = 1.004;/const ONE_PIXEL: f64 = 1.0;/'
cp /tmp/icon_fit.rs $R; cp /tmp/icons.rs $I
exit $bad
