# An emoji font of colored layers keeps its colors at soft edges, on white and on black, with a font
# the check makes for itself (T945; kit/patches/rune).
part emoji-layers 4
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry emojiLayers.tsx --css app.css --out dist/emojiLayers.mjs); }
run() { timeout 120 python3 packages/components/test/emoji_layers.py; }
