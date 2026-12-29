# The menu of a list's rows and of a grid of icons' items: what a secondary press and the menu key are
# about, the outline, the space with no item, an edited name, and items that change meanwhile (T2539).
part row-menu-items 9
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry rowMenuItems.tsx --css app.css --out dist/rowMenuItems.mjs); }
run() { timeout 280 python3 packages/components/test/row_menu_items.py; }
