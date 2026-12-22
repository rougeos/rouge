# Text in a script no loaded font covers draws in its fallback font from its first frame, in fresh
# starts held to two loaded cores; UNJUDGED without a Hebrew and an Arabic font (T356).
part fallback-fonts 4
run() { timeout 400 python3 packages/components/test/fallback_fonts.py; }
