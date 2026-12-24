# The single characters new in Emoji 18.0 draw from an emoji font that has them, and not as missing
# glyphs, with a font the check makes for itself (T652; kit/patches/rune).
part new-emoji 4
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry newEmoji.tsx --css app.css --out dist/newEmoji.mjs); }
run() { timeout 120 python3 packages/components/test/new_emoji.py; }
