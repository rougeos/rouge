# T041, a trial: KIT_ICON_FIT is the largest size that is fitted: unset as 16, 0 as before, 24 the larger ones too.
set -u
bad=0; F=$KIT_JOB_FILES; mkdir -p "$F"
cargo test -q -p kit-core --test icon_fit || bad=1
bash tests/t041/patched.sh /tmp/after.node || exit 1
snap() { KIT_ADDON=/tmp/after.node timeout --kill-after=10 300 "$@" > /tmp/s.log 2>&1 || { tail -5 /tmp/s.log; bad=1; }; }
draw() { local out=$1 only=$2; shift 2; snap env "$@" node packages/canvas/node/cli.mjs snapshot packages/components --only "$only" --scale 1 --out "$out"; }
P="Icons at whole pixels"
draw /tmp/unset "$P"; draw /tmp/none "$P" KIT_ICON_FIT=0; draw /tmp/sixteen "$P" KIT_ICON_FIT=16; draw /tmp/larger "$P" KIT_ICON_FIT=24
same() { diff -rq --exclude='*.json' "$1" "$2" > /tmp/d.log; }
same /tmp/unset /tmp/sixteen && echo "PASS unset is 16" || { echo "FAIL unset is not 16"; bad=1; }
node packages/components/test/icon-fit.mjs /tmp/unset /tmp/none 1 > /tmp/c.log; r=$?; echo "unset against 0: exit $r, $(grep -c ^PASS /tmp/c.log) pass"; [ $r = 0 ] || { grep ^FAIL /tmp/c.log; bad=1; }
node packages/components/test/icon-fit.mjs /tmp/larger /tmp/none 1 > /tmp/c.log; echo "24 against 0: $(grep -c ^PASS /tmp/c.log) pass"; grep ^FAIL /tmp/c.log | cut -c1-120
[ "$(grep -c ^FAIL /tmp/c.log)" = 2 ] && [ "$(grep -c '^FAIL icon-fit.larger.20' /tmp/c.log)" = 2 ] && echo "PASS 24 fits the ones of 20 px, and nothing else changes" || { echo "FAIL 24"; bad=1; }
for v in 0 16 24; do draw "$F/twins-$v" "Icon twins" KIT_ICON_FIT=$v; done
exit $bad
