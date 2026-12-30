# The apps of the last session started again by the desktop's one program under our compositor
# (desktop/apps/shell, T1806): after a sign-out, with one gone and one that ends, one that runs
# already, with the program killed between, with the setting off, with one opened by hand before
# the call comes, with Shift held, the offer's Open and Not Now, the box of the question before a
# sign-out ticked and unticked, and the person's setting. UNJUDGED without the compositor's binary, which every shard
# fetches.
part apps-again 1
# The stand-in for the person's service manager is the one the build job put beside the native module
# (target/addon), or a checkout's own build (desktop/system/target/release); with neither, it is built here
# where cargo is, and apps_again.py says in one FAIL line when there is none.
build() {
  (cd "$kit/../desktop/apps/shell" && timeout 120 node "$cli" build --entry src/main.tsx --css src/app.css --out dist/app.mjs) || return
  (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry restoreWindows.tsx --css app.css --out dist/restoreWindows.mjs) || return
  if [ -x "$kit/target/addon/kit-system-fake-units" ] || [ -x "$kit/../desktop/system/target/release/kit-system-fake-units" ]; then
    :
  elif command -v cargo >/dev/null; then
    (cd "$kit/../desktop/system" && timeout 600 cargo build --release --locked -q -p kit-system-fake-units)
  else
    echo "apps-again: no stand-in of the service manager and no cargo to build it"
  fi
}
run() { timeout 900 python3 ../desktop/apps/shell/test/apps_again.py; }
