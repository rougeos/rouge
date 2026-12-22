# One click that writes two rows in one transaction is drawn whole in the next frame, by every
# live query that reads them, with one render each (T396; the live-query package's own check).
part live-query 3
build() { (cd "$kit/packages/live-query/test/app" && timeout 120 node "$cli" build --entry oneRender.tsx --css "$kit/packages/components/test/app/app.css" --out dist/oneRender.mjs); }
run() { timeout 300 python3 packages/live-query/test/one_render.py; }
