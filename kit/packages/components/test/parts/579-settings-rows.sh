# The last row of the status menus that leads to a page of Settings: there only where Settings has
# the page, and a press asks for that page (T2533).
part settings-rows 1
build() {
  (cd "$kit/../desktop/apps/shell-menubar/test/app" && timeout 120 node "$cli" build --entry settingsRows.tsx --css ../../../shell/src/app.css --out dist/settingsRows.mjs) || return
  if [ -x "$kit/target/addon/kit-system" ] || [ -x "$kit/../desktop/system/target/release/kit-system" ]; then
    :
  elif command -v cargo >/dev/null; then
    (cd "$kit/../desktop/system" && timeout 600 cargo build --release --locked -q)
  else
    echo "settings-rows: no system helper and no cargo to build it"
  fi
}
run() { timeout 300 python3 ../desktop/apps/shell-menubar/test/settings_rows.py; }
