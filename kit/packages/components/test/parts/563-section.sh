# A section of rows: its lines, what presses a row, what is read and reached by Tab, the ring and
# the mark (T1589).
part section 6
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry section.tsx --css app.css --out dist/section.mjs); }
run() { timeout 200 python3 packages/components/test/section.py; }
