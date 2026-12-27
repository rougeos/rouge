# A short click is drawn pressed, and a menu's chosen row blinks before the menu leaves (T1592).
part press-hold 4
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry pressHold.tsx --css app.css --out dist/pressHold.mjs); }
run() { timeout 240 python3 packages/components/test/press_hold.py; }
