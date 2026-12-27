# Emoji as large as the Mac's, at every text size (T131)

**Status: a design note with an estimate. Nothing of it is built, and the owner has not chosen the
size.** (M) measured, (R) read in the renderer's source, in the parts our pin of 2026-12-23 has
unchanged, (C) not tried.

**The Mac's rule (M, Core Text's own numbers).** An emoji's picture is 1.25 em up to 16 pt, then
grows half a point for each point of text (22 pt in 20 pt text), and is 1 em from 24 pt. Its middle
stays 0.375 em above the baseline at every size. A font has one size for all text, so ours can match
one end only: at 84% it is right from 24 pt and about 78% of the Mac's in 12 to 14 pt fields; as
published it is about 95% there and 22% too large in titles.

**Where it would be decided: in the renderer, where a line is shaped.** Not in kit's own text layer:
a field hands the renderer a string and one style, so kit would have to find the emoji again at each
key. Not where glyphs are painted: the pictures would grow and their room would not. The shaper
already knows which ranges are emoji before it shapes, and can already give a range its own size,
height and offset (R). It even has this feature for one Windows font, with one factor for every size
(`optical_scale`, compiled for Windows only) (R). Ours would be a factor that depends on the text's
size, given to the emoji ranges in the first pass. Monospace text is left out: a terminal's cells
are fixed.

**The line's height and the caret (C).** Neither should change. The emoji range keeps the text's line
height, and moves down by 0.375 em of its growth so that its middle stays. The caret and the
selection are the line's box (R), so they stay as tall; the caret's place after an emoji follows its
wider room. Both need a check: fields, a text area, a paragraph without a line height of its own.

**What would differ from text.**
- **Our menus and every control:** nothing, they are the same text.
- **The emoji picker:** nothing, it draws at 28 pt, where the factor is 1.
- **Web views, and other toolkits' apps:** yes, on our system (C). They read the same font and have
  no such rule that I know of, so their emoji in small text would be about 78% of ours. With a size
  set in the font alone, all agree.

**What it costs.**
- To make: about 150 lines in the renderer and one behavior check (C). About an hour of an agent's
  time, most of it two or three hosted jobs of 7 minutes each (the last such job's length, M).
- To carry: one more patch on the fork, beside the 59 patch files we hold today, in the shaping code,
  which upstream changes often: likely work at each move of the pin.

**If the owner chooses the Mac's way,** the font still ships at 84%, since the rule starts from it:
the base system's task need not wait for the patch. If they choose the published size, the font
ships unscaled and there is no patch.
