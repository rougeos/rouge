# A menu that a key opens and closes: the entry highlighted at the opening, the arrows, and where
# the keyboard goes back to (T1790).
part menu-key 4
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry menuKey.tsx --css app.css --out dist/menuKey.mjs); }
run() { timeout 300 python3 packages/components/test/menu_key.py; }
