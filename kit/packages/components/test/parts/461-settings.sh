# Start the shipped Settings bundle with the services available in the headless session.
part settings 1
build() {
  (cd "$kit/../apps/settings" && timeout 120 npm run build)
}
run() {
  timeout 90 python3 ../apps/settings/test/check.py
}
