# A checkbox's label too long for its row wraps, whole, in reach and beside its box (T870).
part checkbox-label 4
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry checkboxLabel.tsx --css app.css --out dist/checkboxLabel.mjs); }
run() { timeout 120 python3 packages/components/test/checkbox_label.py; }
