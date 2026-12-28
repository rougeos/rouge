# A line of Korean breaks at its spaces, in a label, a clamp and a text area, and Chinese and
# Japanese break as before (T2236).
part korean-lines 4
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry koreanLines.tsx --css app.css --out dist/koreanLines.mjs); }
run() { timeout 300 python3 packages/components/test/korean_lines.py; }
