# The app in front asks for a fast core, and an app behind does not, by the kernel's values of its threads
# (T1586). Under our compositor; UNJUDGED without its binary.
part fast-core 10
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry severalWindows.tsx --css app.css --out dist/severalWindows.mjs); }
run() { timeout 240 python3 packages/components/test/fast_core.py; }
