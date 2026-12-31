# A window attaches to its shell with the size of its view, and the shell is told it once (T2918).
part terminal-size 9
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry terminalSize.tsx --css app.css --out dist/terminalSize.mjs); }
run() { timeout 180 python3 packages/components/test/terminal_size.py; }
