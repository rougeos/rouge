# The desktop's own notices in the desktop's one program under our compositor (apps/shell-notices,
# T1781): each made to happen, its banner, the column, the lock and Do Not Disturb, over the system
# helper's stand-ins. UNJUDGED without the compositor's binary, which every shard fetches.
part notices 6
build() {
  (cd "$kit/system" && timeout 600 cargo build --release --locked -q -p kit-system-fake-helper -p kit-system-fake-units -p kit-system-fake-power) &&
    (cd "$kit/apps/shell" && timeout 120 node "$cli" build --entry src/main.tsx --css src/app.css --out dist/app.mjs)
}
run() { timeout 280 python3 apps/shell-notices/test/notices.py; }
