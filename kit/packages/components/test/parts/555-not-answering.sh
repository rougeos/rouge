# Apps that do not answer, in the desktop's bar (desktop/apps/shell-menubar, T662), under our compositor, with an app
# of the check's and its test client, and a stand-in for the service manager: the gray name and menus, the one
# button and its menu, Force Quit, and nothing else moving. UNJUDGED without the compositor's binary.
part not-answering 9
# rouge-menus and the stand-in are the build job's (target/addon) or a checkout's own; with neither, both are built
# here where cargo is, and not_answering.py says in one FAIL line what there is none of.
build() {
  (cd "$kit/../desktop/apps/shell" && timeout 120 node "$cli" build --entry src/main.tsx --css src/app.css --out dist/app.mjs) || return
  (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry exportedMenus.tsx --css app.css --out dist/exportedMenus.mjs) || return
  if [ -x "$kit/target/addon/rouge-menus" ] && [ -x "$kit/target/addon/kit-system-fake-units" ]; then
    :
  elif command -v cargo >/dev/null; then
    (cd "$kit/../desktop/system" && timeout 600 cargo build --release --locked -q -p kit-system -p rouge-menus)
    (cd "$kit/../desktop/system" && timeout 600 cargo build --release --locked -q -p kit-system-fake-units) || true
  else
    echo "not-answering: no rouge-menus or no stand-in, and no cargo to build them"
  fi
}
run() { timeout 280 python3 ../desktop/apps/shell-menubar/test/not_answering.py; }
