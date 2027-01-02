# Task Manager as it ships, then with disposable apps: selecting, quitting and forcing to quit, over the
# stand-in helper (apps/task-manager/test/check.py, T3114). UNJUDGED where the session is not a
# disposable one, or a piece of it is missing.
part task-manager 8
build() {
  (cd "$kit/../apps/task-manager" &&
    timeout 120 "$kit/../tools/yarn" run build &&
    timeout 120 node "$cli" build --entry test/launches.mjs --css src/app.css --out ../../build/task-manager/app.mjs)
}
run() { timeout 150 python3 ../apps/task-manager/test/check.py; }
