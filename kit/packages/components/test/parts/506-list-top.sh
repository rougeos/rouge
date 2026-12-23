# A list shown with one row first in view, clear of its fade or at a distance asked for (T874).
part list-top 1
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry listTop.tsx --css app.css --out dist/listTop.mjs); }
run() { timeout 120 python3 packages/components/test/list_top.py; }
