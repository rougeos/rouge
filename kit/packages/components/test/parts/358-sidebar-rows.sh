# The one row of a sidebar's list whose items have a line under their title: its heights, the places
# of its texts and counts, and what a list outside a sidebar keeps (T1593).
part sidebar-rows 1
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry sidebarRows.tsx --css app.css --out dist/sidebarRows.mjs); }
run() { timeout 120 python3 packages/components/test/sidebar_rows.py; }
