# An app of several windows: each opens and closes by itself, with a size, a title, the keyboard, menus
# and frames of its own; the app's first closes before the others and nothing leans on it; an app ends,
# or goes on, with its last (T820). Its half under our compositor is UNJUDGED without the binary.
part several-windows 2
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry severalWindows.tsx --css app.css --out dist/severalWindows.mjs); }
run() { timeout 240 python3 packages/components/test/several_windows.py; }
