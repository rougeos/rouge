# A quick tile's arrow keeps the look of a press while its menu is open, and loses it however the
# menu is closed (T2373).
part card-menu 9
build() { (cd "$kit/apps/shell-controls/test/app" && timeout 120 node "$cli" build --entry cardMenu.tsx --css ../../../shell/src/app.css --out dist/cardMenu.mjs); }
run() { timeout 200 python3 apps/shell-controls/test/card_menu.py; }
