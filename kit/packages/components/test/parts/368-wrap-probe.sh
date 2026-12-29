# Probe (T1677), not for landing.
part wrap-probe 1
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry wrapProbe.tsx --css app.css --out dist/wrapProbe.mjs); }
run() { timeout 120 python3 packages/components/test/wrap_probe.py; }
