# Settings' Language & Time, over a made-up account and its own folder of languages.
part settings-language 7
build() {
  (cd "$kit/../apps/settings" &&
    timeout 120 node "$cli" build --entry test/password.tsx --css src/app.css --out ../../build/settings-password/app.mjs)
}
run() {
  timeout 90 python3 ../apps/settings/test/check.py language
}
