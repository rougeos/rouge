# Notes' new keys under our compositor, with either shortcut key (apps/notes/test/window.py, T3165).
part notes-window 2
build() { (cd "$kit/../apps/notes" && timeout 120 "$kit/../tools/yarn" run build); }
run() { timeout 200 python3 ../apps/notes/test/window.py; }
