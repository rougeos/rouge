#!/usr/bin/env bash
# Trial only, never to land (T1080): the starts of first_size.py and first_content_mac.py, the state
# before main's fifth tree (old) and with it (new) in turn, each with its own module.
root=$PWD
prepare() {
  cd "$root/$1" || exit 1
  npm ci --no-audit --no-fund >"$root/$1-npm.log" 2>&1 || { tail "$root/$1-npm.log"; exit 1; }
  cd kit/packages/components/test/app || exit 1
  for e in firstSize firstContent; do node ../../../cli/node/cli.mjs build --entry $e.tsx --css app.css --out dist/$e.mjs | tail -1; done
}
(prepare old) && (prepare new) || exit 1
sw_vers -productVersion
for i in 1 2 3 4 5 6; do
  echo "---- round $i: load $(sysctl -n vm.loadavg)"
  ps -Ao %cpu=,comm= -r | head -3
  for s in old new; do
    cd "$root/$s/kit" || exit 1
    export KIT_ADDON=$root/$s-module/kit_node_host.node
    echo "$s:"
    python3 packages/components/test/first_size.py 2>/dev/null | grep -E "^(PASS|FAIL) first-size.first" | python3 "$root/new/kit/tests/ci/trial/ms.py"
    python3 packages/components/test/first_content_mac.py 2>/dev/null | grep -E "launch-to-on-screen"
  done
done
exit 0
