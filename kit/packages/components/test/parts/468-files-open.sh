# Opening documents from the shipped Files app, from each of its views, over stand-in apps
# (apps/files/test/open.py, T2992, T3243). The rest of that check is the part files-open-choices.
part files-open 8
build() { (cd "$kit/../apps/files" && timeout 120 "$kit/../tools/yarn" run build); }
run() { timeout 200 python3 ../apps/files/test/open.py views; }
