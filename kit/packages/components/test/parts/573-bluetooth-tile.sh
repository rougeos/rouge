# A press on the Bluetooth tile where switching off would leave no keyboard: it warns in the menu and
# switches nothing (T2224).
part bluetooth-tile 1
build() { (cd "$kit/../desktop/apps/shell-controls/test/app" && timeout 120 node "$cli" build --entry bluetoothTile.tsx --css ../../../shell/src/app.css --out dist/bluetoothTile.mjs); }
run() { timeout 300 python3 ../desktop/apps/shell-controls/test/bluetooth_tile.py; }
