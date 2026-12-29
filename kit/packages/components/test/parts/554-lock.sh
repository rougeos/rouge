# The program that draws the locked screen, as it ships, under our compositor (desktop/apps/lock, T2218): at rest
# while open, its first picture, the dots, the button for Return, a second display, a sleep, and killed or
# stopped in the middle of a password. UNJUDGED without the compositor's binary, which every shard fetches.
part lock 8
build() {
  (cd "$kit/../desktop/apps/lock" && timeout 120 node "$cli" build --entry src/main.tsx --css src/app.css --out dist/app.mjs) || return
  # The system helper and the stand-in power service: the build job's, or built here where cargo is.
  if [ -x "$kit/target/addon/kit-system-fake-power" ] || [ -x "$kit/../desktop/system/target/release/kit-system-fake-power" ]; then
    :
  elif command -v cargo >/dev/null; then
    (cd "$kit/../desktop/system" && timeout 600 cargo build --release --locked -q)
  fi
}
run() { timeout 300 python3 ../desktop/apps/lock/test/lock.py; }
