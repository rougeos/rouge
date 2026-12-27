# An app that is started again brings back the windows it had, by one launch `restore` that names them,
# and the launches that come meanwhile wait for them (T426; test/restore.py). UNJUDGED without our
# compositor's binary.
part window-restore 1
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry restoreWindows.tsx --css app.css --out dist/restoreWindows.mjs); }
run() { timeout 240 python3 packages/components/test/restore.py; }
