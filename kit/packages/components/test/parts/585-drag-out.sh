# A row and a text dragged to another app's window, a drag let go over nothing and one ended by
# Escape, under our compositor (T1627). The GTK window needs GTK 4 unpacked in DRAG_TOOLKITS: on a
# GitHub runner the part fetches it (Fedora's own packages, nothing cached; T2800), elsewhere it is
# UNJUDGED unless DRAG_TOOLKITS is given.
# UNJUDGED without the compositor's binary, which every shard fetches.
part drag-out 4
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry dragOut.tsx --css app.css --out dist/dragOut.mjs && timeout 120 node "$cli" build --entry dropTarget.tsx --css app.css --out dist/dropTarget.mjs && timeout 120 node "$cli" build --entry dropSurface.tsx --css app.css --out dist/dropSurface.mjs && timeout 120 node "$cli" build --entry dragMany.tsx --css app.css --out dist/dragMany.mjs && timeout 120 node "$cli" build --entry dropField.tsx --css app.css --out dist/dropField.mjs)
  [ -n "${GITHUB_ACTIONS:-}" ] || return 0
  # About 14 s; a mirror that does not answer gets a second try.
  for try in 1 2; do
    TOOLKITS_ONLY="gtk4 python3-gobject gobject-introspection" timeout 90 sh "$kit/../desktop/compositor/test/toolkits/fetch.sh" "$kit/../build/gtk" && return 0
    echo "drag-out: GTK 4 could not be fetched (try $try)"
  done; }
run() {
  [ ! -e "$kit/../build/gtk/root/done" ] || export DRAG_TOOLKITS="${DRAG_TOOLKITS:-$kit/../build/gtk}"
  timeout 360 python3 packages/components/test/drag_out.py
}
