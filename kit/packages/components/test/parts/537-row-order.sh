# What a screen reader that remembers the rows is told when they change their order (T3087).
part row-order 5
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry rowOrder.tsx --css app.css --out dist/rowOrder.mjs); }
run() { timeout 200 python3 packages/components/test/row_order.py; }
