# The music of a person who goes behind another person's desktop is paused (desktop/apps/shell, T2489), under our
# compositor, with stand-in players on a private bus. UNJUDGED without the compositor's binary, which every
# shard fetches.
part music-behind 8
# (The stand-ins as for app-icons, whose part says where they are from.)
build() {
  (cd "$kit/../desktop/apps/shell" && timeout 120 node "$cli" build --entry src/main.tsx --css src/app.css --out dist/app.mjs) || return
  if [ -x "$kit/target/addon/kit-system-fake-player" ] || [ -x "$kit/../desktop/system/target/release/kit-system-fake-player" ]; then
    :
  elif command -v cargo >/dev/null; then
    (cd "$kit/../desktop/system" && timeout 600 cargo build --release --locked -q -p kit-system-fake-helper -p kit-system-fake-units -p kit-system-fake-status-app -p kit-system-fake-player)
  else
    echo "music-behind: no stand-ins of the system helper and no cargo to build them"
  fi
}
run() { timeout 200 python3 ../desktop/apps/shell/test/music.py; }
