# The menus of an app's windows on the session bus, for the desktop alone: who may read and press them, and
# what of a change is told to whom (T741). UNJUDGED without our compositor's binary.
part exported-menus 1
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry exportedMenus.tsx --css app.css --out dist/exportedMenus.mjs); }
run() { timeout 180 python3 packages/components/test/exported_menus.py; }
