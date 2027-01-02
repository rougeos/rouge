# The list of apps in Files' Apps place, pressed in the shipped bundle over stand-in apps and a
# stand-in apps service (T771; apps/files/test/apps_window.py).
part files-apps 10
build() { (cd "$kit/../apps/files" && timeout 120 "$kit/../tools/yarn" run build); }
run() { timeout 200 python3 ../apps/files/test/apps_window.py; }
