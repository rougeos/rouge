# Open With over a system app's own files (desktop/apps/open-with, T2994), under our compositor, with real
# apps' entries and the person's list of choices. UNJUDGED without the compositor's binary, which every shard
# fetches.
part open-with-files 6
build() {
  (cd "$kit/../desktop/apps/open-with" && timeout 120 node "$cli" build --entry test/app/files.tsx --css ../shell/src/app.css --out test/app/dist/files.mjs)
}
run() { timeout 280 python3 ../desktop/apps/open-with/test/open_with_files.py; }
