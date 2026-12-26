# A line that ends at a soft hyphen (U+00AD) shows a hyphen, which has its room in the line; the text
# is said and copied as it was, and no font is looked up for the mark (T958).
part soft-hyphens 3
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry softHyphens.tsx --css app.css --out dist/softHyphens.mjs); }
run() { timeout 180 python3 packages/components/test/soft_hyphens.py; }
