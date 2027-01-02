# Terminal's columns keep their part of the window (T3162): its own screens over a stand-in service,
# split, dragged, resized and opened again.
part terminal-panels 9
build() { (cd "$kit/../apps/terminal" && timeout 120 node "$cli" build --entry test/app/panels.tsx --css src/app.css --out test/app/dist/panels.mjs); }
run() { timeout 220 python3 ../apps/terminal/test/panels.py; }
