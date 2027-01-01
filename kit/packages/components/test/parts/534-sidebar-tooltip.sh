# A sidebar row's tooltip: its delay and warm window, none over a button or a row without one, the
# name where it is cut, after a scroll, and the row's description to a screen reader (T1974).
part sidebar-tooltip 2
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry sidebarTooltip.tsx --css app.css --out dist/sidebarTooltip.mjs); }
run() { timeout 180 python3 packages/components/test/sidebar_tooltip.py; }
