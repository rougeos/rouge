# The pages of the installer's stick against the service's stand-in (desktop/apps/installer, T2445).
part installer 2
build() {
  (cd "$kit/../desktop/apps/installer" && timeout 120 node "$cli" build --entry src/main.tsx --css src/app.css --out dist/app.mjs)
}
run() { timeout 600 python3 ../desktop/apps/installer/test/check.py; }
