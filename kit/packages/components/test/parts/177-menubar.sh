# The menu bar as it ships, in the desktop's one program (desktop/apps/shell-menubar, T430, in desktop/apps/shell,
# T809): shown along the top, 28 high, its height
# reserved, never the keyboard; the focused app's name following a fake feed, the clock following
# the session's zone and the battery from a stand-in of the power service (T2223), each read as words
# from the inspect tree, which holds a shell surface's content (T543); the overlay of Caps Lock and of the
# volume, the volume over the system helper and its stand-in sound server (T555); the brightness
# keys over menubar.py's stand-in of the power service (T1262); what plays in the middle, over a
# stand-in player, and the level beside it, around a camera housing too (nowPlaying.py, T555); the
# song's own picture there, through the artwork program (nowPlayingArtwork.py, T677). The helper is
# the one the build job put beside the native module (target/addon/kit-system), or a checkout's
# own build (desktop/system/target/release/kit-system); with neither, it is built here where cargo is (the
# build machine, a developer's), and menubar.py says in one FAIL line when there is none.
part menubar 9
build() {
  (cd "$kit/../desktop/apps/shell" && timeout 120 node "$cli" build --entry src/main.tsx --css src/app.css --out dist/app.mjs) || return
  (cd "$kit/../desktop/apps/shell" && timeout 120 node "$cli" build --entry ../shell-menubar/test/app/level.tsx --css src/app.css \
    --out ../shell-menubar/test/app/dist/level.mjs) || return
  if { [ -x "$kit/target/addon/kit-system" ] && [ -x "$kit/target/addon/kit-system-fake-player" ] &&
    [ -x "$kit/target/addon/kit-system-fake-power" ] && [ -x "$kit/target/addon/kit-system-fake-artwork" ]; } ||
    { [ -x "$kit/../desktop/system/target/release/kit-system-fake-player" ] && [ -x "$kit/../desktop/system/target/release/kit-system-fake-power" ] &&
      [ -x "$kit/../desktop/system/target/release/kit-system-fake-artwork" ]; }; then
    :
  elif command -v cargo >/dev/null; then
    (cd "$kit/../desktop/system" && t=$(date +%s) && timeout 600 cargo build --release --locked -q &&
      echo "menubar: the system helper built in $(( $(date +%s) - t )) s")
  else
    echo "menubar: no system helper and no cargo to build it"
  fi
}
run() {
  local failed=0
  timeout 300 python3 ../desktop/apps/shell-menubar/test/menubar.py || failed=$?
  timeout 150 python3 ../desktop/apps/shell-menubar/test/nowPlaying.py || failed=$((failed + $?))
  timeout 240 python3 ../desktop/apps/shell-menubar/test/nowPlayingArtwork.py || failed=$((failed + $?))
  return "$failed"
}
