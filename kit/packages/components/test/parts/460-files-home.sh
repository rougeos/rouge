# Files in a generated Home. The second entry drives a reopen in the same process (T552), and the last
# check restarts it under our compositor, which has it bring its window back (T426).
part files-home 7
build() {
  (cd "$kit/../apps/files" && timeout 120 "$kit/../tools/yarn" run build &&
    timeout 120 node "$cli" build --entry test/reopen.ts --css src/app.css --out dist/reopen.mjs &&
    timeout 120 node "$cli" build --entry test/saveReturn.ts --css src/app.css --out dist/saveReturn.mjs &&
    timeout 120 node "$cli" build --entry test/appKinds.ts --css src/app.css --out dist/appKinds.mjs)
}
run() {
  timeout 120 python3 ../apps/files/test/check.py &&
    timeout 210 python3 ../apps/files/test/check.py copy &&
    timeout 240 python3 ../apps/files/test/check.py trash &&
    timeout 150 python3 ../apps/files/test/check.py places &&
    timeout 120 python3 ../apps/files/test/reopen.py &&
    timeout 120 python3 ../apps/files/test/back.py &&
    timeout 150 python3 ../apps/files/test/save_return.py &&
    timeout 120 python3 ../apps/files/test/app_kinds.py
}
