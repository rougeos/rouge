# The menu of a sidebar's rows: the row a secondary press and the menu key are about, the outline, a row
# that opens nothing and the keyboard's ring on it (T2060).
part row-menu-sidebar 7
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry rowMenuSidebar.tsx --css app.css --out dist/rowMenuSidebar.mjs); }
run() { timeout 240 python3 packages/components/test/row_menu_sidebar.py; }
