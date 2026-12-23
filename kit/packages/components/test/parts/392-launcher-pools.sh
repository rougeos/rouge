# The two scripts that start an installed app limit the C library's memory pools to two, and no
# program the app starts is handed that limit (T522).
part launcher-pools 4
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry pools.tsx --css app.css --out dist/pools.mjs); }
run() { timeout 120 python3 packages/cli/test/launcher_pools.py; }
