# Focus scopes: two panels of one window each handle Delete and Select All; a key and the menu bar
# run the panel the focus is in, or was in last, and the first panel has the focus at start, in a
# window that is active and in one that opens without the keyboard (T094, D220). About 5 s, in
# shard 1 (docs/ci.md, "The behaviour shards").
part commands 1
build() { (cd "$kit/apps/canvas/test/app" && timeout 120 node "$cli" build --entry panelCommands.tsx --css "$kit/packages/components/test/app/app.css" --out dist/panelCommands.mjs); }
run() { timeout 300 python3 apps/canvas/test/commands.py; }
