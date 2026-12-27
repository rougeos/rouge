# The lock screen as the owner settled it (T310): the one bar at the top right with the people in
# it, the clock's roll over the gold, and signing in and locking again in the live canvas entry,
# with the password field focused while the flakes still glide.
part lock-screen 3
build() {
  local app
  for app in lockBar lockRoll lockMove; do
    (cd "$kit/apps/prototypes/test/app" && timeout 120 node "$cli" build --entry "$app.tsx" --css app.css --out "dist/$app.mjs")
  done
}
run() { timeout 200 python3 apps/prototypes/test/lock_screen.py; }
