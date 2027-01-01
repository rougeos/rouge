# Files in a generated Home. The second entry drives a reopen in the same process (T552), and the last
# check restarts it under our compositor, which has it bring its window back (T426). `check.py drag`
# drags out of its window under our compositor, into Kit's drop target and a GTK 4 window, which on
# a GitHub runner the part fetches as drag-out does (T3143).
part files-home 7
build() {
  (cd "$kit/../apps/files" && timeout 120 "$kit/../tools/yarn" run build &&
    timeout 120 node "$cli" build --entry test/reopen.ts --css src/app.css --out dist/reopen.mjs &&
    timeout 120 node "$cli" build --entry test/saveReturn.ts --css src/app.css --out dist/saveReturn.mjs) &&
    (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry dropTarget.tsx --css app.css --out dist/dropTarget.mjs) || return
  [ -n "${GITHUB_ACTIONS:-}" ] && [ ! -e "$kit/../build/gtk/root/done" ] || return 0
  for try in 1 2; do
    TOOLKITS_ONLY="gtk4 python3-gobject gobject-introspection" timeout 90 sh "$kit/../desktop/compositor/test/toolkits/fetch.sh" "$kit/../build/gtk" && return 0
    echo "files-home: GTK 4 could not be fetched (try $try)"
  done
}
run() {
  [ ! -e "$kit/../build/gtk/root/done" ] || export DRAG_TOOLKITS="${DRAG_TOOLKITS:-$kit/../build/gtk}"
  timeout 120 python3 ../apps/files/test/check.py &&
    timeout 200 python3 ../apps/files/test/check.py drag &&
    timeout 150 python3 ../apps/files/test/check.py copy &&
    timeout 240 python3 ../apps/files/test/check.py trash &&
    timeout 120 python3 ../apps/files/test/reopen.py &&
    timeout 120 python3 ../apps/files/test/back.py &&
    timeout 150 python3 ../apps/files/test/save_return.py
}
