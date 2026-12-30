# The icons of apps in the menu bar (desktop/apps/shell-menubar, T2301), in the desktop's one program under our
# compositor, with stand-ins for the apps and the service manager: whose they are, and what Open,
# Quit and Force Quit do. UNJUDGED without the compositor's binary, which every shard fetches.
part app-icons 10
# The stand-ins are the ones the build job put beside the native module (target/addon), or a checkout's
# own build (desktop/system/target/release); with neither, they are built here where cargo is, and appIcons.py
# says in one FAIL line when there are none.
build() {
  (cd "$kit/../desktop/apps/shell" && timeout 120 node "$cli" build --entry src/main.tsx --css src/app.css --out dist/app.mjs) || return
  if [ -x "$kit/target/addon/kit-system-fake-status-app" ] || [ -x "$kit/../desktop/system/target/release/kit-system-fake-status-app" ]; then
    :
  elif command -v cargo >/dev/null; then
    (cd "$kit/../desktop/system" && timeout 600 cargo build --release --locked -q -p kit-system-fake-helper -p kit-system-fake-units -p kit-system-fake-status-app)
  else
    echo "app-icons: no stand-ins of the system helper and no cargo to build them"
  fi
}
run() { timeout 280 python3 ../desktop/apps/shell-menubar/test/appIcons.py; }
