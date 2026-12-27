# An app that starts programs while the graphics libraries are opened does not meet a driver that
# is being closed (T1887). FAIL on main.
part graphics-drivers 6
build() {
  # The build job's driver, or this machine's own build of it where there is a compiler.
  if command -v gcc >/dev/null; then
    mkdir -p "$kit/target/addon"
    gcc -shared -fPIC -Wall -o "$kit/target/addon/kit-refusing-driver.so" "$kit/tests/tools/refusing-driver.c"
  fi
  (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry spawns.tsx --css app.css --out dist/spawns.mjs)
}
run() { timeout 120 python3 packages/components/test/graphics_drivers.py; }
