# The desktop's program and a window app told to end at every moment of their start (T3004;
# desktop/apps/shell/test/early_end.py): SIGTERM, a leaving compositor, a sign-out and the compositor gone, every 100 ms to
# past the first frame; none ends by another signal or later than 1 s (UNJUDGED without the
# compositor's binary).
part early-end 10
build() {
  (cd "$kit/../desktop/apps/shell" && timeout 120 node "$cli" build --entry src/main.tsx --css src/app.css --out dist/app.mjs)
  (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry shell.tsx --css app.css --out dist/shell.mjs)
}
run() { timeout 900 python3 ../desktop/apps/shell/test/early_end.py --step 100; }
