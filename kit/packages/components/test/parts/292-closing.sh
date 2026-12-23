# The app's last moment as its process ends: a write held in onClosing is on disk after a close
# and after SIGTERM, SIGINT or SIGHUP; a handler that never returns is ended at the bound (T432).
# Its half under our compositor is UNJUDGED without the compositor's binary.
part closing 2
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry closing.tsx --css app.css --out dist/closing.mjs); }
run() { timeout 180 python3 packages/components/test/closing.py; }
