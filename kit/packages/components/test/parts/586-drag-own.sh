# A program hears of its own drags, what they carry and how they ended, and what order its end and
# a panel's request come in (T2903), under our compositor. GTK 4 as for drag-out (585).
# UNJUDGED without the compositor's binary, which every shard fetches.
part drag-own 3
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry dragOwn.tsx --css app.css --out dist/dragOwn.mjs && timeout 120 node "$cli" build --entry dropSurface.tsx --css app.css --out dist/dropSurface.mjs)
  [ -n "${GITHUB_ACTIONS:-}" ] || return 0
  [ -e "$kit/../build/gtk/root/done" ] && return 0
  for try in 1 2; do
    TOOLKITS_ONLY="gtk4 python3-gobject gobject-introspection" timeout 90 sh "$kit/../desktop/compositor/test/toolkits/fetch.sh" "$kit/../build/gtk" && return 0
    echo "drag-own: GTK 4 could not be fetched (try $try)"
  done; }
run() {
  [ ! -e "$kit/../build/gtk/root/done" ] || export DRAG_TOOLKITS="${DRAG_TOOLKITS:-$kit/../build/gtk}"
  timeout 280 python3 packages/components/test/drag_own.py
}
