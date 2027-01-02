# Start the shipped Settings bundle: its links, places and what each piece of hardware shows.
part settings 1
build() {
  (cd "$kit/../apps/settings" && timeout 120 "$kit/../tools/yarn" run build)
}
run() {
  timeout 90 python3 ../apps/settings/test/check.py pages
}
