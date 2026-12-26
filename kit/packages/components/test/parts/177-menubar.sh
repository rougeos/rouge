# The menu bar as it ships, in the desktop's one program (apps/shell-menubar, T430, in apps/shell,
# T809): shown along the top, 28 high, its height
# reserved, never the keyboard; the focused app's name following a fake feed, the clock following
# the session's zone and the battery read from a fake power-supply folder, each read as words from
# the inspect tree, which holds a shell surface's content (T543); the overlay of Caps Lock and of the
# volume, the volume over the system helper and its stand-in sound server (T555); the brightness
# keys over menubar.py's stand-in of the power service (T1262). The helper is
# the one the build job put beside the native module (target/addon/kit-system), or a checkout's
# own build (system/target/release/kit-system); with neither, it is built here where cargo is (the
# build machine, a developer's), and menubar.py says in one FAIL line when there is none.
part menubar 1
build() {
  (cd "$kit/apps/shell" && timeout 120 node "$cli" build --entry src/main.tsx --css src/app.css --out dist/app.mjs) || return
  if [ -x "$kit/target/addon/kit-system" ] || [ -x "$kit/system/target/release/kit-system" ]; then
    :
  elif command -v cargo >/dev/null; then
    (cd "$kit/system" && t=$(date +%s) && timeout 600 cargo build --release --locked -q &&
      echo "menubar: the system helper built in $(( $(date +%s) - t )) s")
  else
    echo "menubar: no system helper and no cargo to build it"
  fi
}
run() { timeout 180 python3 apps/shell-menubar/test/menubar.py; }
