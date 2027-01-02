#!/usr/bin/env bash
# Trial only (T3192), removed before the branch lands. From kit/.
cli=$PWD/packages/cli/node/cli.mjs
eval "$(tests/lib/session.sh start 2)"
bar=../desktop/apps/shell-menubar
src=$bar/src/useSystemMenu.ts
build() { (cd ../desktop/apps/shell && node "$cli" build --entry src/main.tsx --css src/app.css --out dist/app.mjs >/dev/null); }
(cd packages/components/test/app && node "$cli" build --entry launches.tsx --css app.css --out dist/launches.mjs >/dev/null && node "$cli" build --entry shell.tsx --css app.css --out dist/shell.mjs >/dev/null)
cp $src /tmp/new.ts
git show 14f0a180ad:desktop/apps/shell-menubar/src/useSystemMenu.ts > $src 2>/dev/null || { git fetch -q --depth 1 origin 14f0a180ad72d8c1 2>/dev/null; cp $bar/test/menu_probe_old.txt $src; }
build; cp ../desktop/apps/shell/dist/app.mjs /tmp/app-old.mjs
cp /tmp/new.ts $src; build; cp ../desktop/apps/shell/dist/app.mjs /tmp/app-new.mjs
one() { cp /tmp/app-$1.mjs ../desktop/apps/shell/dist/app.mjs; echo "=== $1 $2"; timeout 280 python3 $bar/test/menu_key.py | grep -E '^(PASS|FAIL) menu-key\.(opens-as|and-a-second)|failures' | cut -c1-250; }
for i in 1 2 3 4; do for v in old new; do one $v idle; done; done
for p in $(seq 1 16); do (while :; do :; done) & done
for i in 1 2 3 4 5 6; do for v in old new; do one $v loaded16; done; done
kill $(jobs -p)
