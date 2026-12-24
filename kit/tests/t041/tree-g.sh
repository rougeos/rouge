# T041, a trial: the landing branch's content on the seventh tree with the patched renderer: the rule's tests, types, the
# plain tests, the pictures' part whole, and every component picture with the fit and without it.
set -u
bad=0; F=$KIT_JOB_FILES; mkdir -p "$F"
step() { echo "== $1"; shift; local s=$SECONDS; "$@"; local r=$?; echo "exit $r, $((SECONDS - s)) s"; [ $r = 0 ] || bad=1; return $r; }
step "the rule's tests" cargo test -q -p kit-core --test icon_fit
step "types" node ../node_modules/typescript/bin/tsc -p .
for p in components icons; do step "plain tests of $p" sh -c "node --test packages/$p/test/*.test.mjs > /tmp/$p.log 2>&1; r=\$?; grep -E '^# (pass|fail)|^not ok|^ℹ (pass|fail)' /tmp/$p.log | head -20; exit \$r"; done
step "the patched module" bash tests/t041/patched.sh /tmp/after.node || exit 1
bash tests/t041/full.sh part || bad=1
snap() { KIT_ADDON=/tmp/after.node KIT_ICON_FIT=$3 timeout --kill-after=10 900 node packages/canvas/node/cli.mjs snapshot packages/components --out "$1" --scale $2 > "$1.log" 2>&1 || { echo "snapshot $1: exit $?"; grep -E 'FAIL|rror' "$1.log" | head -8; bad=1; }; }
for s in 1 2; do snap /tmp/off-$s $s 0; snap /tmp/on-$s $s 1; node tests/t041/same.mjs /tmp/off-$s /tmp/on-$s $s $([ $s = 1 ] && echo "$F/scale-1") > /tmp/same-$s.txt; head -4 /tmp/same-$s.txt; [ $s = 1 ] || grep -q ', 0 changed' /tmp/same-$s.txt || bad=1; done
cp /tmp/same-*.txt "$F/"
exit $bad
