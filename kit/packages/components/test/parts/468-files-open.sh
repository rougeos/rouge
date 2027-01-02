# Opening documents from the shipped Files app, and Open With…, over stand-in apps
# (apps/files/test/open.py, T2992, T3243).
part files-open 8
build() { (cd "$kit/../apps/files" && timeout 120 "$kit/../tools/yarn" run build); }
run() { timeout 200 python3 ../apps/files/test/open.py; }
