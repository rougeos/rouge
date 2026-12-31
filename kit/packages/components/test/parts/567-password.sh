# The password field: its text never reaches the app, nor do the keys that say something of it, and it is
# wiped from the process's memory (D248, T1825).
part password 7
build() {
  (cd "$kit/packages/components/test/app" &&
    timeout 120 node "$cli" build --entry password.tsx --css app.css --out dist/password.mjs &&
    timeout 120 node "$cli" build --entry passwordWindows.tsx --css app.css --out dist/passwordWindows.mjs)
}
run() { timeout 300 python3 packages/components/test/password.py; }
