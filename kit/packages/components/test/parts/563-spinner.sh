# The spinner draws nothing for its first 300 ms unless immediate, has a name for a screen reader
# (T1609), and shows a share that moves (T1925).
part spinner 4
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry spinner.tsx --css app.css --out dist/spinner.mjs); }
run() { timeout 120 python3 packages/components/test/spinner.py; }
