# The sound menu under the bar's item and the column's tile, with its volume row and its choice of
# output and microphone, over the system helper and its stand-in sound server (T2222).
part sound-menu 8
build() {
  (cd "$kit/../desktop/apps/shell-controls/test/app" && timeout 120 node "$cli" build --entry soundMenu.tsx --css ../../../shell/src/app.css --out dist/soundMenu.mjs) || return
  if [ -x "$kit/target/addon/kit-system" ] || [ -x "$kit/../desktop/system/target/release/kit-system" ]; then
    :
  elif command -v cargo >/dev/null; then
    (cd "$kit/../desktop/system" && timeout 600 cargo build --release --locked -q)
  else
    echo "sound-menu: no system helper and no cargo to build it"
  fi
}
run() { timeout 300 python3 ../desktop/apps/shell-controls/test/sound_menu.py; }
