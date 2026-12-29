# The session's first windows against our compositor, pixman and gles: the painter and the
# development strip from a pieces folder, under NOTIFY_SOCKET; a window opened at READY=1 lies
# above the strip (T351). Then the desktop's program alone, whose every reserving surface is waited
# for (T780). UNJUDGED without the compositor's binary, FAIL on main.
part session-start 2
build() {
  (cd "$kit/../desktop/apps/shell" && timeout 120 node "$cli" build --entry src/main.tsx --css src/app.css --out dist/app.mjs)
}
run() { timeout 300 python3 packages/components/test/session_start.py; }
