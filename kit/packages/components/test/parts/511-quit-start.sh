# An app that quits in the same turn as it asks for another app lets that request go out first, within
# a bound, and not when a signal ends it (T1230).
part quit-start 2
build() {
  (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry lifetime.tsx --css app.css --out dist/lifetime.mjs) || return
  (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry starter.tsx --css app.css --out dist/starter.mjs)
}
run() { timeout 200 python3 packages/components/test/quit_start.py; }
