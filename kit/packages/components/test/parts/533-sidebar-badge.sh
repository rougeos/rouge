# A sidebar row whose name and word do not both fit: the word is left out, the name, a count and the
# button stay (T1974).
part sidebar-badge 7
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry badgeSidebar.tsx --css app.css --out dist/badgeSidebar.mjs); }
run() { timeout 120 python3 packages/components/test/sidebar_badge.py; }
