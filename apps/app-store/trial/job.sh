#!/usr/bin/env bash
# T3101: the whole measurement, on a hosted runner, from kit/ with the built modules there.
set -euo pipefail
cd ..
app=apps/app-store
out=$PWD/build/t3101
mkdir -p "$out" node_modules/effect
curl -sfL https://registry.npmjs.org/effect/-/effect-4.2.3.tgz -o "$out/effect.tgz"
echo "sha512-$(openssl dgst -sha512 -binary "$out/effect.tgz" | base64 -w0)" | grep -qx 'sha512-2PnV/2Esh4NoB315HaDO9XCQDoSOkIXjfcUXbdLfM+or8GG0qfKZD34Kk15t10nbotUvYfj1dbz2RgvWFs/XiA=='
tar xzf "$out/effect.tgz" -C node_modules/effect --strip-components=1
echo "node $(node --version), $(nproc) processors, $(uname -m)"

echo "== builds"
(cd $app && node trial/build.mjs)
echo "== the order in which things arrive"
cp $app/trial/turns.mjs "$out/turns.mjs"
node "$out/turns.mjs"

echo "== Software's tests, as it is and with the controller in Effect"
cp $app/src/useCatalogImport.ts "$out/original.ts"
(cd $app && node --test test/*.test.mjs 2>&1 | grep -E '^. (tests|pass|fail|skipped|duration_ms) ') || true
cp $app/trial/useCatalogImport.ts $app/src/useCatalogImport.ts
(cd $app && node --test test/*.test.mjs > "$out/tests-ctrl.log" 2>&1) || true
grep -E '^. (tests|pass|fail|skipped|duration_ms) |^not ok|^ *✖' "$out/tests-ctrl.log" | head -40
cp "$out/original.ts" $app/src/useCatalogImport.ts

echo "== type check of the whole workspace (tsc -p kit), 7 runs each in turns"
for i in 1 2 3 4 5 6 7; do
  for v in base ctrl wide; do
    [ $v = base ] || cp $app/trial/useCatalogImport.ts $app/src/useCatalogImport.ts
    [ $v != wide ] || cp $app/trial/wider.ts $app/src/wider.ts
    node_modules/.bin/tsc -p kit --extendedDiagnostics > "$out/tsc-$v-$i.log" 2>&1 || { head -30 "$out/tsc-$v-$i.log"; }
    printf '%s %s ' "$v" "$i"
    grep -E '^(Files|Types|Instantiations|Memory used|Check time|Total time)' "$out/tsc-$v-$i.log" | tr -s ' ' | tr '\n' ';'
    echo
    cp "$out/original.ts" $app/src/useCatalogImport.ts
    rm -f $app/src/wider.ts
  done
done

echo "== starts"
eval "$(kit/tests/lib/session.sh start 1)"
(cd $app && ROUNDS=${ROUNDS:-30} python3 trial/measure.py)
kit/tests/lib/session.sh stop
