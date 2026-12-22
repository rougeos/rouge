# Fade truncation: the fade where a one-line text is cut, none where it fits, its side for a
# Hebrew title, over an opaque and a translucent ground, light and dark; the whole string as
# the accessible name (T315).
part truncate-fade 3
run() { timeout 300 python3 packages/components/test/truncate_fade.py; }
