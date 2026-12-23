# Tab enters a group of options at the chosen one, and quick arrow keys lose no step (T915).
part radio-tab 4
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry radioTab.tsx --css app.css --out dist/radioTab.mjs); }
run() { timeout 120 python3 packages/components/test/radio_tab.py; }
