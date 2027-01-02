# Preview's new keys under our compositor, with either shortcut key (apps/preview/test/window.py, T3165).
part preview-window 2
build() { (cd "$kit/../apps/preview" && timeout 120 "$kit/../tools/yarn" run build); }
run() { timeout 200 python3 ../apps/preview/test/window.py; }
