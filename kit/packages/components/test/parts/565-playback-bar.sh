# The playback bar under a person's hand: a press, a drag, Escape, a player that never answers,
# another item under the pointer, the keyboard, right to left and assistive technology (T2902).
part playback-bar 5
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry playbackBar.tsx --css app.css --out dist/playbackBar.mjs); }
run() { timeout 200 python3 packages/components/test/playback_bar.py; }
