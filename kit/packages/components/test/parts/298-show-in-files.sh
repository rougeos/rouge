# "Show in Files" (T1041; docs/proposals/show-in-files.md): an app asks a stand-in for Files to show
# one measured item. A refusal and an item that changed leave its window and its place as they were
# and open none; the window comes forward only when its code says so; no name, path or identity is
# in an answer or a log.
part show-in-files 6
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry showFiles.tsx --css app.css --out dist/showFiles.mjs); }
run() { timeout 240 python3 packages/components/test/show_in_files.py; }
