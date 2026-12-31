# A press on the sidebar row that is selected already: what calls `onPressSelected` and what does not,
# and a sidebar without it (T2926).
part sidebar-again 7
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry sidebarAgain.tsx --css app.css --out dist/sidebarAgain.mjs); }
run() { timeout 240 python3 packages/components/test/sidebar_again.py; }
