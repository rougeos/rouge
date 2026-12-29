# The commands of the app in front, in the launcher and in its list of shortcuts (desktop/apps/shell-launcher, T741): found,
# run in their own window or nowhere, and an app that does not answer. UNJUDGED without the compositor's binary, which every shard fetches.
part launcher-commands 10
# rouge-menus is the build job's (target/addon) or a checkout's own (desktop/system/target/release); with neither, it is
# built here where cargo is, and commands.py says in one FAIL line when there is none.
build() {
  (cd "$kit/../desktop/apps/shell" && timeout 120 node "$cli" build --entry src/main.tsx --css src/app.css --out dist/app.mjs) || return
  (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry exportedMenus.tsx --css app.css --out dist/exportedMenus.mjs) || return
  if [ -x "$kit/target/addon/rouge-menus" ] || [ -x "$kit/../desktop/system/target/release/rouge-menus" ]; then
    :
  elif command -v cargo >/dev/null; then
    (cd "$kit/../desktop/system" && timeout 600 cargo build --release --locked -q -p kit-system -p rouge-menus)
  else
    echo "launcher-commands: no rouge-menus and no cargo to build it"
  fi
}
run() {
  local failed=0
  timeout 200 python3 ../desktop/apps/shell-launcher/test/commands.py || failed=$((failed + $?))
  timeout 200 python3 ../desktop/apps/shell-launcher/test/shortcuts.py || failed=$((failed + $?))
  return $failed
}
