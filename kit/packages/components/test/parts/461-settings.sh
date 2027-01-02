# Start the shipped Settings bundle, then the same window with a disposable account.
part settings 1
build() {
  (cd "$kit/../apps/settings" &&
    timeout 120 "$kit/../tools/yarn" run build &&
    timeout 120 node "$cli" build --entry test/password.tsx --css src/app.css --out ../../build/settings-password/app.mjs)
}
run() {
  timeout 180 python3 ../apps/settings/test/check.py
}
