# Files in a generated Home. The second entry drives a reopen in the same process (T552).
part files-home 1
build() {
  (cd "$kit/../apps/files" && timeout 120 npm run build &&
    timeout 120 node "$cli" build --entry test/reopen.ts --css src/app.css --out dist/reopen.mjs)
}
run() {
  timeout 120 python3 ../apps/files/test/check.py &&
    timeout 120 python3 ../apps/files/test/reopen.py
}
