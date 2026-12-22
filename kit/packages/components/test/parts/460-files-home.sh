# Files in a generated Home, through the real folder cache and SQLite window state (T484).
part files-home 1
build() { (cd "$kit/../apps/files" && timeout 120 npm run build); }
run() { timeout 120 python3 ../apps/files/test/check.py; }
