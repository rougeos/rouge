# Asking which app opens a file, Open With…, and what Files' columns view opens
# (apps/files/test/open.py, T3243). The rest of that check is the part files-open.
part files-open-choices 10
build() { (cd "$kit/../apps/files" && timeout 120 "$kit/../tools/yarn" run build); }
run() { timeout 200 python3 ../apps/files/test/open.py choices; }
