# A row and a text dragged to another app's window, a drag let go over nothing and one ended by
# Escape, under our compositor (T1627). The GTK window needs GTK 4 unpacked in DRAG_TOOLKITS: on a
# GitHub runner the part fetches it (Fedora's own packages, nothing cached; T2800), elsewhere it is
# UNJUDGED unless DRAG_TOOLKITS is given.
# UNJUDGED without the compositor's binary, which every shard fetches.
part drag-out 3
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry dragOut.tsx --css app.css --out dist/dragOut.mjs && timeout 120 node "$cli" build --entry dropTarget.tsx --css app.css --out dist/dropTarget.mjs)
  [ -z "${GITHUB_ACTIONS:-}" ] || TOOLKITS_ONLY="gtk4 python3-gobject gobject-introspection" timeout 180 sh "$kit/../desktop/compositor/test/toolkits/fetch.sh" "$kit/../build/gtk" || echo "drag-out: GTK 4 could not be fetched"; }
run() {
  [ ! -e "$kit/../build/gtk/root/done" ] || export DRAG_TOOLKITS="${DRAG_TOOLKITS:-$kit/../build/gtk}"
  timeout 200 python3 packages/components/test/drag_out.py
}
