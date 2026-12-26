# The apps of the last session started again by the desktop's one program under our compositor
# (apps/shell, T1806): after a sign-out, with one gone and one that ends, one that runs
# already, with the program killed between, and with the setting off. UNJUDGED without the compositor's binary, which every shard
# fetches.
part apps-again 1
build() {
  (cd "$kit/system" && timeout 600 cargo build --release --locked -q -p kit-system-fake-units) &&
    (cd "$kit/apps/shell" && timeout 120 node "$cli" build --entry src/main.tsx --css src/app.css --out dist/app.mjs)
}
run() { timeout 400 python3 apps/shell/test/apps_again.py; }
