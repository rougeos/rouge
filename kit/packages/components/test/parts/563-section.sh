# A section of rows: its lines, what presses a row, what is read and reached by Tab, the ring and
# the mark (T1589); parts that are no rows, a row that acts and a status that is announced (T1630).
part section 6
build() {
  (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry section.tsx --css app.css --out dist/section.mjs &&
    timeout 120 node "$cli" build --entry sectionParts.tsx --css app.css --out dist/sectionParts.mjs)
}
run() { timeout 300 python3 packages/components/test/section.py; }
