# The menus of the app in front in the desktop's bar (desktop/apps/shell-menubar, T2369), under our compositor, with an app
# of the check's and with Files: opened, run in their own window or nowhere, and an app that does not answer.
# UNJUDGED without the compositor's binary, which every shard fetches.
part app-menus 9
# rouge-menus is the build job's (target/addon) or a checkout's own (desktop/system/target/release); with neither, it is
# built here where cargo is, and app_menus.py says in one FAIL line when there is none.
build() {
  (cd "$kit/../desktop/apps/shell" && timeout 120 node "$cli" build --entry src/main.tsx --css src/app.css --out dist/app.mjs) || return
  (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry exportedMenus.tsx --css app.css --out dist/exportedMenus.mjs) || return
  (cd "$kit/../apps/files" && timeout 120 node "$cli" build) || return
  if [ -x "$kit/target/addon/rouge-menus" ] || [ -x "$kit/../desktop/system/target/release/rouge-menus" ]; then
    :
  elif command -v cargo >/dev/null; then
    (cd "$kit/../desktop/system" && timeout 600 cargo build --release --locked -q -p kit-system -p rouge-menus)
  else
    echo "app-menus: no rouge-menus and no cargo to build it"
  fi
}
run() { timeout 280 python3 ../desktop/apps/shell-menubar/test/app_menus.py; }
