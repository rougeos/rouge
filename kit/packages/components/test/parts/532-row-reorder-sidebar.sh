# A sidebar's rows dragged into another order: the place asked for, what asks nothing, records that
# change under a held row and the scroll at the edge (T2060).
part row-reorder-sidebar 7
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry reorderSidebar.tsx --css app.css --out dist/reorderSidebar.mjs); }
run() { timeout 240 python3 packages/components/test/row_reorder_sidebar.py; }
all
