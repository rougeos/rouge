# Settings with a disposable account: Developer Mode, changing the password and what apps may do.
part settings-account 10
build() {
  (cd "$kit/../apps/settings" &&
    timeout 120 node "$cli" build --entry test/password.tsx --css src/app.css --out ../../build/settings-password/app.mjs)
}
run() {
  timeout 90 python3 ../apps/settings/test/check.py account
}
