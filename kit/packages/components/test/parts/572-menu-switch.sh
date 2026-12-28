# A menu's row that is a switch: turned by the pointer, a held press, the keys and an assistive
# client, the menu staying open (T1897).
part menu-switch 4
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry menuSwitch.tsx --css app.css --out dist/menuSwitch.mjs); }
run() { timeout 300 python3 packages/components/test/menu_switch.py; }
