# Where Files' Open and Save dialogs begin: by the kind of file and by where the app last confirmed,
# also after a restart (T3241; apps/files/test/dialog_folder.py).
part files-dialog-folder 4
build() {
  (cd "$kit/../apps/files" && timeout 120 "$kit/../tools/yarn" run build &&
    timeout 120 node "$cli" build --entry test/dialogFolder.ts --css src/app.css --out dist/dialogFolder.mjs)
}
run() {
  timeout 120 python3 ../apps/files/test/dialog_folder.py
}
