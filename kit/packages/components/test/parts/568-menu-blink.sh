# A chosen menu row blinks while its menu leaves (T1592): the menu is gone at once, its picture
# stays 0.1 s, and a key or a press made right after the choice arrives after it, in the window and
# in a surface of its own. UNJUDGED without the compositor's binary.
part menu-blink 4
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry menuBlink.tsx --css app.css --out dist/menu_blink.mjs); }
run() { OS_PART=1 timeout 240 python3 packages/components/test/menu_blink.py; }
