# The desktop at rest wakes the processor only for a change (T3046): the painter, the desktop's
# program and the lock's under our compositor, left alone, and each program's wakes counted over a
# minute. UNJUDGED without the compositor's binary, which every shard fetches.
part at-rest 6
build() {
  local app
  for app in shell shell-painter lock; do
    (cd "$kit/../desktop/apps/$app" && timeout 120 node "$cli" build --entry src/main.tsx --css src/app.css --out dist/app.mjs) || return
  done
  if [ -x "$kit/target/addon/kit-system-fake-power" ] || [ -x "$kit/../desktop/system/target/release/kit-system-fake-power" ]; then
    :
  elif command -v cargo >/dev/null; then
    (cd "$kit/../desktop/system" && timeout 600 cargo build --release --locked -q)
  fi
}
run() { timeout 200 python3 ../desktop/apps/shell/test/at_rest.py; }
