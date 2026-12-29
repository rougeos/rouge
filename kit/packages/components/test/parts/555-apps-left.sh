# Which apps the desktop's one program finds left with neither a window nor an icon in the bar (desktop/apps/shell,
# T486), under our compositor, with stand-ins for the apps and the service manager. UNJUDGED without
# the compositor's binary, which every shard fetches.
part apps-left 10
# (The stand-ins as for app-icons, whose part says where they are from.)
build() {
  (cd "$kit/../desktop/apps/shell" && timeout 120 node "$cli" build --entry src/main.tsx --css src/app.css --out dist/app.mjs) || return
  if [ -x "$kit/target/addon/kit-system-fake-status-app" ] || [ -x "$kit/../desktop/system/target/release/kit-system-fake-status-app" ]; then
    :
  elif command -v cargo >/dev/null; then
    (cd "$kit/../desktop/system" && timeout 600 cargo build --release --locked -q -p kit-system-fake-helper -p kit-system-fake-units -p kit-system-fake-status-app)
  else
    echo "apps-left: no stand-ins of the system helper and no cargo to build them"
  fi
}
run() { timeout 280 python3 ../desktop/apps/shell/test/left.py; }
