# The desktop's own notices in the desktop's one program under our compositor (desktop/apps/shell-notices,
# T1781): each made to happen, its banner, the column, the lock and Do Not Disturb, over the system
# helper's stand-ins. UNJUDGED without the compositor's binary, which every shard fetches.
part notices 3
# The stand-ins are the ones the build job put beside the native module (target/addon), or a
# checkout's own build (desktop/system/target/release); with neither, they are built here where cargo is,
# and notices.py says in one FAIL line when there are none.
build() {
  (cd "$kit/../desktop/apps/shell" && timeout 120 node "$cli" build --entry src/main.tsx --css src/app.css --out dist/app.mjs) || return
  if [ -x "$kit/target/addon/kit-system-fake-helper" ] || [ -x "$kit/../desktop/system/target/release/kit-system-fake-helper" ]; then
    :
  elif command -v cargo >/dev/null; then
    (cd "$kit/../desktop/system" && timeout 600 cargo build --release --locked -q -p kit-system-fake-helper -p kit-system-fake-units -p kit-system-fake-power)
  else
    echo "notices: no stand-ins of the system helper and no cargo to build them"
  fi
}
run() { timeout 280 python3 ../desktop/apps/shell-notices/test/notices.py; }
