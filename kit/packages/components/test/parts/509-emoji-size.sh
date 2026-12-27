# Emoji are larger than small text, as the Mac draws them, and nothing else of the line changes, with
# a font the check makes for itself (T131; kit/patches/rune).
part emoji-size 4
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry emojiSize.tsx --css app.css --out dist/emojiSize.mjs); }
run() { timeout 120 python3 packages/components/test/emoji_size.py; }
