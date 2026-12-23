# A virtual list that does not move tells its app nothing, while the app commits elsewhere or at
# rest, and the range it tells at its end is never one whose first row is past its last (T471).
part range 3
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry range.tsx --css app.css --out dist/range.mjs); }
run() { timeout 180 python3 packages/components/test/range.py; }
