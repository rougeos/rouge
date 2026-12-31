# The accent a person chooses: a window, a shell surface and an app behind Flatpak's proxy follow it while
# they run, and they and the desktop's program have it in their first frame; the painter's pieces too (T1530).
# The painter's are UNJUDGED without the compositor's binary, which every shard fetches.
part accent 4
build() {
  (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry accent.tsx --css app.css --out dist/accent.mjs) || return
  (cd "$kit/../desktop/apps/shell" && timeout 120 node "$cli" build --entry src/main.tsx --css src/app.css --out dist/app.mjs)
}
run() { timeout 300 python3 packages/components/test/accent.py; }
