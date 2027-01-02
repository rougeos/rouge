# Files dragged out of Files' window under our compositor, into Kit's drop target and a GTK 4 window,
# which on a GitHub runner the part fetches as drag-out does (T3143; apps/files/test/check.py drag).
part files-drag 4
build() {
  (cd "$kit/../apps/files" && timeout 120 "$kit/../tools/yarn" run build) &&
    (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry dropTarget.tsx --css app.css --out dist/dropTarget.mjs) || return
  [ -n "${GITHUB_ACTIONS:-}" ] && [ ! -e "$kit/../build/gtk/root/done" ] || return 0
  for try in 1 2; do
    TOOLKITS_ONLY="gtk4 python3-gobject gobject-introspection" timeout 90 sh "$kit/../desktop/compositor/test/toolkits/fetch.sh" "$kit/../build/gtk" && return 0
    echo "files-drag: GTK 4 could not be fetched (try $try)"
  done
}
run() {
  [ ! -e "$kit/../build/gtk/root/done" ] || export DRAG_TOOLKITS="${DRAG_TOOLKITS:-$kit/../build/gtk}"
  timeout 200 python3 ../apps/files/test/check.py drag
}
