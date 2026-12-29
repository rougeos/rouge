# The last row of the status menus that leads to a page of Settings: there only where Settings has
# the page, and a press asks for that page (T2533).
part settings-rows 1
build() { (cd "$kit/apps/shell-menubar/test/app" && timeout 120 node "$cli" build --entry settingsRows.tsx --css ../../../shell/src/app.css --out dist/settingsRows.mjs); }
run() { timeout 300 python3 apps/shell-menubar/test/settings_rows.py; }
