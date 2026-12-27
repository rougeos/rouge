# Emoji as large as the Mac's, at every text size (T131)

**Status: chosen by the owner on 2026-12-27 ("As close as possible to Mac size is what we're aiming
for."), and built.** The renderer's rule is on in the framework. The font at 84% is an element of the
base's, and goes into the first image with this framework: the rule over the font as published would
draw emoji too large in small text; the font at 84% without the rule, too small in fields. (M)
measured, (R) read in the renderer's source.

**The Mac's rule (M, Core Text's own numbers).** An emoji's picture is 1.25 em up to 16 pt, then
grows half a point for each point of text (22 pt in 20 pt text), and is 1 em from 24 pt. Its middle
stays 0.375 em above the baseline at every size. A font has one size for all text, so a font alone
matches one end only: at 84% it is right from 24 pt and about 78% of the Mac's in 12 to 14 pt fields;
as published it is about 95% there and 22% too large in titles.

**Where it is decided: in the renderer's shaper**, which knows which characters are emoji. Not in
kit's own text layer: a field hands the renderer a string and one style, so kit would have to find
the emoji again at each key. Not where glyphs are painted: the pictures would grow and their room
would not. The patch is `patches/rune/emoji-by-text-size.patch`; its note is in
`patches/rune/README.md`. The framework turns the rule on with one line (`paint::text_look`).

**Only the picture and its width change.** The shaper scales an emoji's glyphs and moves them down so
that the middle stays; the run's own measures stay the text's. Giving the emoji's range a larger size
would not do: the caret is as tall as the line or the letters on it, whichever reaches further (R),
so it would grow with the emoji, and an underline would step down under each.

**What differs from text.**
- **Menus and every control:** nothing, they are the same text. **The emoji picker:** nothing, it
  draws at 28 pt, where the rule changes nothing.
- **Monospace text:** an emoji stays one em there, since a terminal's cells are fixed.
- **Its room:** 1.25 em in small text, where the Mac leaves about 1.31: whole points there, ours not
  rounded.
- **Web views, and other toolkits' apps:** they read the same font and have no such rule. GTK 4, Qt 6
  and Chromium draw an emoji at the text's size (M), so in small text theirs are 78% of ours.
- **A text cut to its box:** the tallest emoji reach 1.016 em above the baseline, the interface
  font's ascent is 0.969 em. In a cut text of 12 to 16 pt they lose one device pixel at the top at
  some scales (M, with the real font).

**What it costs.** One more patch carried on the fork, in the shaping code, which upstream changes
often: likely work at each move of the pin.
