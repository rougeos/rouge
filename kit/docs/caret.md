# The text caret

The owner asked (2026-12-16): "can we match the macOS cursor: rounded + fade in and out." This
page holds what the insertion point of current macOS AppKit text fields does, as measured, and
how kit draws its own. The tokens are in [`design/theme.css`](../design/theme.css) (`--caret-*`)
and described in [`design/tokens.md`](../design/tokens.md).

## What macOS does (measured)

Measured on 2026-12-16 in the macOS test VM: macOS 27.0.1, one display of 1920 × 1200 at scale
1.0 and 60 Hz, reduced motion off, no caret blink settings of its own (the
`NSTextInsertionPointBlinkPeriodOn` and `…Off` defaults unset). A small AppKit app of ours showed
a focused `NSTextField` and an `NSTextView`, 13 pt system font, in light and dark, and read the
caret three ways:

1. **Its own objects.** AppKit draws the caret with an insertion indicator view (a subview of the
   field's text overlay, or of the text view). The app read that view's layer tree (sizes, corner
   radius and curve, colour) and the animations on it (durations, key times, values, timing
   functions), and drew its layer at 16 × to see the shape.
2. **Its presentation opacity**, sampled every 4 ms from the layer's presentation copy, through
   focus, typing, arrow keys, clicks, selecting, and the window losing and regaining key status
   (keys and clicks sent to the app's own window as synthetic events).
3. **The screen**, captured in bursts of about 30 pictures a second, to confirm that what the
   objects say is what is drawn.

| What | Measured | How, and its error |
|---|---|---|
| Width | 2 pt, centred on the insertion point (x − 1 to x + 1) | layer bounds; exact. Screen: a 2 px column |
| Height | from the font's ascender above the baseline to its descender below it, each rounded to a whole point; a paragraph line height taller than the font's grows it upwards (see "Height" below) | layer bounds against the line's baseline; exact |
| Ends | fully round: corner radius 1.1 pt, circular curve (not continuous) | layer properties; exact. The 16 × drawing shows coverage reaching the full width about 1.1 pt from each end; on screen the end pixels are lighter (antialiased) |
| Colour | the system's text insertion point colour, which is the accent colour at full opacity, in light and in dark (blue on the VM: sRGB 0, 0.478, 1.0) | layer background colour resolved in each appearance; screen pixels agree |
| Cycle | 1.000 s, repeating while nothing happens | the animation group's duration; exact |
| Solid | 537.5 ms per cycle (500 ms plus the first held step of each fade) | key times; exact. On screen within one frame (17 ms) |
| Fade out | 1 → 0.75 → 0.5 → 0.25 → 0, each level held 37.5 ms: three in-between levels, at zero 150 ms after the fade starts | key times and values of a discrete keyframe animation; exact. On screen the steps were 32 to 36 ms apart (frame quantization) |
| Hidden | 237.5 ms at zero (200 ms plus the first held step of the fade in) | key times; exact. On screen 248 ms, within one frame |
| Fade in | 0 → 0.25 → 0.5 → 0.75 → 1 in the same 37.5 ms steps | as the fade out |
| Fades are | stepped (held levels), not smooth | discrete calculation mode; the screen shows held levels |
| After activity | solid for 0.65 s, then the cycle starts at the fade out | the animation is added 0.65 s after the last activity, starting 0.65 s into its group. First visible change measured at 0.696 to 0.714 s after the activity (typing 0.711, arrow 0.714, click 0.703, window key again 0.70, focus 0.696), ±17 ms |
| While typing | solid: each key sets it to full opacity at once, even mid-fade; the cycle restarts 0.65 s after the last key | presentation samples; screen |
| Arrow key, click | same as a key | presentation samples |
| Focus, window becomes key, selection collapses | appears with a 250 ms fade (0 → 1, curve cubic-bezier(0.25, 0.1, 0.25, 1), CSS's `ease`), then the cycle 0.65 s later | the opacity animation's duration and timing function; screen burst 0.06, 0.55, 0.83, 1.0 |
| Non-empty selection | hidden at once | the view is hidden; screen constant within one picture (66 ms) |
| Window not key | hidden at once | screen shows nothing |

**System settings** (read, none changed): reduced motion is off; an accessibility preference for
a caret that does not blink exists on this macOS (off here), and the indicator observes it.
Nothing on the indicator refers to reduced motion, so reduced motion is inferred not to change
the caret; this was not tried, since settings were not to be changed.

## The blink kit draws, and where each number comes from

| Token | Value | From |
|---|---|---|
| `--caret-on` | 500 ms | the animation's key times: solid for 537.5 ms a cycle, of which 37.5 ms is the first held step of the fade out |
| `--caret-fade-out` | 150 ms | key times: 1 → 0.75 → 0.5 → 0.25 → 0, each level held 37.5 ms |
| `--caret-off` | 200 ms | key times: 237.5 ms at zero, of which 37.5 ms is the first held step of the fade in |
| `--caret-fade-in` | 150 ms | as the fade out |
| `--caret-fade-steps` | 4 | the four levels of each fade, in a discrete keyframe animation |
| solid after activity | 650 ms (fade-in + on) | the animation added 0.65 s after the last activity, starting 0.65 s into its group; first visible change 0.696 to 0.714 s after a key, click or focus on screen (±17 ms) |

All from the table above (AppKit's own animation objects, read in the macOS test VM, and
confirmed on screen); the values are AppKit's exact ones, so the cycle is 1.000 s.

## Height

**Since T207 (2026-12-18) the caret is the line box**, and a text field's line is the font's own
(12 pt text on 15, 13 on 16, 14 on 17; `line` in `packages/components/src/scale.ts`, every control's since D98), so
the caret is as tall as AppKit's at the same text size and stands where the line stands. The owner,
after comparing our line heights with macOS's: "Could we match the macOS line heights at a same
given font size?" and "ANd revert the carret/selection changes, so that they again match line
height." The token is `--caret-extent: 1` (the whole line box). What follows in this section, down to
"Selection", is the history of T048, when the caret was hung from the baseline on a taller line;
that way of drawing it (`--caret-extent: font`, and the renderer's `CaretStyle::baseline` under
it) was removed at the renderer's first rebase (T042), since nothing used it after T207.

Measured on 2026-12-17 in the macOS test VM with `tests/bench/appkit/caret.swift` (a focused
`NSTextField` per font and size, and `NSTextView`s; the insertion indicator's frame against the
first line's baseline, in points):

| Font | Size | Ascender, descender (pt) | Caret top above, bottom below the baseline |
|---|---|---|---|
| Inter | 11 | 10.66, 2.65 | 11, 3 |
| Inter | 12 | 11.62, 2.89 | 12, 3 |
| Inter | 13 | 12.59, 3.14 | 13, 3 |
| Inter | 14 | 13.56, 3.38 | 14, 3 |
| Inter | 18 | 17.44, 4.34 | 17, 4 |
| Inter | 24 | 23.25, 5.79 | 23, 6 |
| Inter | 36 | 34.88, 8.68 | 35, 9 |
| Menlo | 11 | 10.21, 2.59 | 10, 3 |
| Menlo | 24 | 22.28, 5.66 | 22, 6 |
| Menlo | 36 | 33.42, 8.49 | 33, 8 |
| system | 12 to 36 | | the same rule |
| system | 11 | 10.63, 2.32 | 11, 3 (the one exception seen) |

So AppKit's caret reaches round(ascender) above the baseline and round(descender) below it, in
whole points at every scale. In a text view whose paragraph line height is 18 (13 pt text) it is
15 above and 3 below: the extra height goes above. Our text area is compared with a text view at
the font's own line height (13 above, 3 below).

Kit drew it the same way from T048 to T207 (`--caret-extent: font`): the core holds the rule
(`CaretExtent::around_baseline`), the backend gives it the ascender and descender of the font the
renderer draws the field's text with (any size, Inter or Commit Mono), and the renderer hangs the
caret from the baseline its glyphs are drawn on (a change in our fork of it), each end
rounded to a whole device pixel, so the gap between caret and text is the same at every display
scale.

The renderer's change: the caret's style could give its span as points above and below the baseline
(`CaretStyle::baseline`, kit/patches/rune/README.md, "Text caret: hung from the drawn baseline").
The renderer takes the baseline of the caret's line, rounds it to the device pixel as it rounds
the glyphs' baseline, and rounds each end of the caret to a whole device pixel from there. On an
empty line (an empty field, a blank line of a text area) it takes the base font's baseline, so
the caret stands where it does beside text.

Measured from pictures on Linux (`test/caret_height.py`, 2026-12-17), in points above and below
the foot of an H, light and dark the same:

| Text | AppKit | Ours, scale 1 | Ours, scale 2 | Before, scale 1 | Before, scale 2 |
|---|---|---|---|---|---|
| 12 pt (small field) | 12, 3 | 12.01, 3.01 | 12.02, 3.02 | 11.82, 2.82 | 11.26, 3.26 |
| 13 pt (regular field) | 13, 3 | 13.01, 3.01 | 13.02, 3.02 | 12.91, 2.91 | 12.38, 3.38 |
| 14 pt (large field) | 14, 3 | 14.01, 3.01 | 14.02, 3.02 | 13.57, 3.57 | 13.49, 3.49 |
| 13 pt, text area, lines 1 and 2 | 13, 3 | 13.01, 3.01 | 13.02, 3.02 | 12.91, 2.91 | 12.38, 3.38 |

"Before" is `--caret-extent: 1.21em`, centred on the line box: the right height within 0.35 pt,
but low, and by a different amount at each scale, since the renderer snaps the text's baseline to
the pixel and did not snap the caret. If the font's metrics cannot be read, the backend falls
back to that centred caret, 1.21 em tall. The caret's x, its width (2.00 pt) and the selection
highlight (the line box: 16, 18 and 20 pt in the three fields) are the same in both (since T181 the highlight is the caret's height: "Selection").

## Place along the line

**The caret's middle is the insertion point,** 1 pt to each side of it, as AppKit's is (T821).

- At the start of a line the left half stands in the field's padding, and it is drawn whole there, also
  where the text is longer than its field and is cut at the padding.
- A caret 3 device pixels wide (scale 1.5) cannot be centered on a pixel's edge: it is half a device pixel off.
- A field with no padding keeps the caret inside its box, so there it starts at the text's edge.

Until T821 the renderer held the caret inside the text, so at the start of every line, and in an empty
field, it stood 1 pt too far right, over the first letter or the placeholder's. Everywhere else it was centered
already. The repair is a patch of the renderer (`patches/rune/caret-into-padding.patch`).

Measured from pictures on Linux (`caret-place.*` in `test/caret_height.py`, 2026-12-23), five fields, light and dark
the same: the caret's middle less the insertion point, in points. The insertion point is the edge of a selection
made from it.

| | Scale 1 | Scale 1.5 | Scale 2 |
|---|---|---|---|
| Start of a line, before | 1.00 | 1.00 | 1.00 |
| Start of a line | 0.00 | 0.33 either way | 0.00 |
| Inside a line, at its end (before and after) | 0.00 | 0.33 either way | 0.00 |

Not measured: a right-to-left line's start, and a field the app lays out itself.

## Selection

**Since T207 (2026-12-18) a line's highlight is its line box**, as the caret is ("Height"): the
caret, each selected line's highlight and the line are one height, at one place, as AppKit draws
them in a text field and in a text view at the font's own line height. A selection over several
lines is equal bands that touch, with no gap and no overlap. The owner, on T181's result: "You've
fixed the text selection height so that it matches the cursor, but now multi line selection looks
weird." The cause was the line: macOS has nothing between its caret and its line, and we had a
16 pt caret on 18 pt lines, so the first band was 16 pt and each later one 18, with the text at its
bottom. The owner: "Yes so I think we need to match carret + selection + line height. The question
then is whether we should lower the line height on inputs, including textareas, right? Let's try it
and see how it feels.", then "ANd revert the carret/selection changes, so that they again match
line height." So the fields' line is the font's own and the backend no longer asks the renderer for
`selection_follows` (T181's), which stayed in the renderer unused until the rebase of T042
dropped it.

Measured from pictures on Linux (`test/caret_height.py`, 2026-12-18), light and dark the same; the
caret's top and bottom in device pixels of the field's picture, against the line box's:

| Field | Scale 1: caret, line box | Scale 2: caret, line box | Against the baseline, scale 1 / 2 (AppKit) |
|---|---|---|---|
| 12 pt text input (15 pt line in 20) | 3.0–18.0, 3–18 | 6.0–36.0, 6–36 | 12.0 above, 3.0 below / 11.5, 3.5 (12, 3) |
| 13 pt text input (16 in 24) | 4.0–20.0, 4–20 | 8.0–40.0, 8–40 | 13.0, 3.0 / 12.5, 3.5 (13, 3) |
| 14 pt text input (17 in 28) | see below | see below | |
| 13 pt text area, lines 1 and 2 | 7.0–23.0, 7–23; 23.0–39.0, 23–39 | 14.0–46.0; 46.0–78.0, the same | 13.0, 3.0 / 12.5, 3.5 (13, 3) |
| text areas at 12, 13, 14 pt, every line of four | each line's box within 0.04 px | within 0.04 px | |

Against AppKit: in a 16 pt line the renderer puts the baseline at the line's top plus half the
leading plus the ascender (0.13 + 12.59 = 12.73 pt) and rounds it to the device pixel: 13 pt at
scale 1, exactly AppKit's 13 above and 3 below; 12.5 at scale 2, so the text there stands half a
point (one device pixel) higher in its line than AppKit's, which puts the baseline at the rounded
ascender (13). The same at 12 and 14 pt. That is a sub-pixel difference of where the renderer puts
a baseline in its box; it is reported, not chased.

A selection of everything in four-line text areas at 12, 13 and 14 pt, at both scales: the
highlighted rows are exactly from the first line box's top to the last's bottom, no row unpainted
and none painted twice. The selections over several lines of T181 (ending at a line's start, from
the blank line, across a line of two boxes in mixed directions) hold the same way.

Single-line fields keep their height (20, 24, 28 pt) and their text where it was: the line is
centred, so the baseline is where the control's line put it. At 12 and 13 pt the text is on the
same pixel at scales 1 and 2 (baseline 15 and 17 px at scale 1, 29 and 33 at scale 2, before and
after). A 17 pt line in a 28 pt control would start on a half point (5.5 pt below the field's top),
and the renderer rounds the text's box to the device pixel, half up: at scale 1 the text stood a
pixel lower than before (baseline 20 px, not 19). `fieldInset` in `scale.ts` starts such a line an
eighth of a point higher (5.375 pt; since D98 that is the large size's `lower`, -0.125, which every
control's label takes too), which rounds to the pixel the text had at scales 1 and 2; the
caret and the highlight, the line box, go with it: at scale 1 the caret's ends fall between pixels
(5.375 to 22.375) while the highlight's rows are whole (the renderer rounds a highlight, not a
caret drawn from the line box); at scale 2 the caret is 10.75 to 44.75 px.

Selectable text that is not a field (`select-text`) always highlighted its line box: unchanged.

### Text that is not a field (T187)

A text with `select-text` is selected as a field's text is: a drag from letter to letter, a double
click for the word, over wrapped lines and across the runs in a sentence. Its highlight is a field's,
the line box tall in `--color-selection`; `selection:bg-*` on the text gives it a color of its own.
`select-text` on an element that holds such texts makes them one selection, as a page's paragraphs
are (T2575): `select.across-*` of the Tasks app's check on Linux, `select-across.mac` on macOS.

Until 2026-12-23 that color was the renderer's own, white at 20%: gray on a dark surface, and not to be
seen on a light one, though the text was selected and copied. So T181 took it that a label does not
select. The core now gives the design's (`theme::selection`), which `backend-rune` sets on every
selectable text.

The inspect interface's `snapshot` draws a field's highlight and not a label's. The check reads the
compositor's picture instead: `label-selection.*` (`packages/components/test/label_selection.py`),
light and dark, with the same word selected in a field beside it: one width, one height (16 pt at 13 pt
text).

### Square corners (T207, 2026-12-22)

The owner, on the selection over several lines drawn as one shape with rounded outer ends (below):
"Let's not round text selection." So every selection highlight has square corners: within one line
and over several lines, in text inputs, text areas and search fields, and in selectable text that
is not a field (`select-text`, inline text). Nothing else changed: over several lines the
selection is still one shape, each line it runs past the end of is still highlighted to the text's
edge, and the highlight is still as tall as the line.

The radius is a constant of the core, `theme::SELECTION_RADIUS` (0), not a design token, so that no
theme rounds the highlight again. The renderer drew a 2 pt radius as a constant in four places (a
field's selection, selectable text's, positioned text's, and the inspect recording's boxes); our
fork reads one process-wide setting there instead (`SelectionStyle::set_corner_radius`,
kit/patches/rune/README.md, "Text selection: one corner radius for every highlight"), which the
backend sets from the constant before the first frame (`paint::text_look`, where a window's app
and where the picture runtime are made). It is the framework's one look, not a prop.

### Over several lines: one shape (T207, 2026-12-21)

The owner, asked about the two differences from macOS that were left (rounded corners on every
line, and a line's highlight ending at its last character): "Round only at first and last line.
Extend hightlights to end of line." So in every field, on every platform, a selection over
several lines is one shape, as AppKit draws it in a text view:

- every line the selection runs past the end of is highlighted to the text's edge on the side the
  line ends: the right for a left-to-right paragraph, the left for a right-to-left one; every line
  after the first from the edge it starts on. So a line in the middle, blank or not, spans the
  text's whole width (the content box: the field less its padding and hairline), the first line
  starts at the selection's start, and the last line stops at its last selected character;
- the rows of a paragraph that wraps are lines in this sense;
- only the shape's outer corners were rounded (2 pt, as before): the first line's top corners and
  the last line's bottom ones; since "Square corners" above they are square too. The joins are
  square, a step between two lines of different extent too. The lines' boxes are the line boxes
  on whole device pixels, so they touch with no gap and no row painted twice;
- a selection within one line ends at its characters (its corners were rounded until "Square
  corners").

A line whose line break is selected runs to the edge too, whether or not it is the last line of
the selection, as on macOS: the selection goes on past its end. So Select All over text that ends
in a line break ("H one\nH two\n") runs the last line of text to the edge, the shape's bottom
there; the empty line after the final break holds no character and shows nothing (the caret
would stand there). The same holds for one line selected with its break (from its start to the
next line's start): it reaches the edge.

The renderer draws it (`CaretStyle::selection_one_shape`, kit/patches/rune/README.md, "Text
selection: a field's selection over several lines as one shape"); the backend asks for it on every
field's caret (`paint::caret_style`). Selectable text that is not a field (`select-text`, inline
text) is drawn by a different function of the renderer, which joins words flowed as separate texts,
and is unchanged but for its corners: each line its own box, square since "Square corners". The
code view is not selectable.

Measured from pictures on Linux (`test/selection_shape.py`, the `caret` behaviour part), scale 1
and 2, light and dark, in 240 pt text areas: three lines from mid-line to mid-line, the same over a
blank line, one line, right-to-left paragraphs, one paragraph wrapping onto three rows, and Select
All over a trailing break. Each line's ends are within a device pixel of the caret's place or the
text's edge (9 pt in from each side of a regular text area), and every pixel of the two rows either
side of each join is the highlight's colour within 3 levels. Corners: until "Square corners" the
outer corner pixels showed under 60% of the highlight and the joins' over 90%, and a selection
within one line drew the same picture, byte for byte, as before the change; since then every corner
pixel (the outer ends, the joins, a selection within one line, and each of two shapes that do not
meet) must show over 90% of it. Selectable text that is not a field is not pictured: the headless
session makes no selection in it (T181).

### T181: the highlight as tall as a shorter caret (history)

The owner (2026-12-18): "I see that we've decreased the caret size, but not the text selection
size. They should be the same size. Let me know if that's a problem for multi-line selection."
So a field's selection highlight spans what the caret spans: on every line, from the caret's top
to its bottom (13 above and 3 below the baseline for 13 pt text, 16 pt, where the line box is 18
pt), each end on the same device pixel as the caret's. Over several lines, each line's highlight
reaches up to the bottom of the line above's, so there is no stripe between selected lines: the
first line's top is the caret's, the last line's bottom is the caret's, and the extra height of a
line box goes above each later line's text, as AppKit puts it.

What macOS does, measured on 2026-12-18 in the macOS test VM (macOS 27.0.1, scale 1) with
`tests/bench/appkit/selection.swift`, from the frames of AppKit's selection views and from the
window's pixels down a column:

| Where | Caret, above and below the baseline (pt) | Highlight (pt) |
|---|---|---|
| Field, system 11 / 13 | 11, 3 / 13, 3 | the same, at the same place |
| Field, Inter 12 / 13 / 14 | 12, 3 / 13, 3 / 14, 3 | the same |
| Text view, 13 pt, the font's own line height | 13, 3 on every line | 13, 3 on every line |
| Text view, line height 18 | 15, 3 | 15, 3 (the extra goes above) |
| Text view, line height 24 | 21, 3 | 21, 3 |
| Text view, four lines selected | | one run of pixels, no gap: AppKit draws the first line's part, one rectangle for the middle lines, and the last line's |

So AppKit draws the highlight as tall as the caret on every line, and continuous over several
lines, which is what kit drew from T181 to T207. Our caret stays at the font's height in a text area whose line is
taller (T048 compared the text area with a text view at the font's own line height), so on our
18 pt lines the 2 pt between two lines' carets belongs to the lower line's highlight. One
difference remained until T207's second step: AppKit highlights a line whose selection runs past
its end out to the text area's right edge, where kit's highlight ended at the line's last selected
character (a line break showed as a space's width); see "Over several lines: one shape".

Selectable text that is not a field (`select-text`) has no caret, and its highlight is the line
box; under a pointer drag or a double click in the headless session it showed no selection at all
(T181), so it is not pictured here.

The renderer's change (kit/patches/rune/README.md, "Text selection: a field's highlight as tall
as its caret", T181): `CaretStyle::selection_follows`, off by default. With it, each line's
highlight takes the span the caret takes on that line, computed by the same function, and from the
second line on reaches up to the line above's bottom. The backend sets it on every field's caret
(`paint::caret_style`), from T181 to T207.

Measured from pictures on Linux with the patch (`test/caret_height.py`, 2026-12-18), in points
above and below the baseline, light and dark the same, at scales 1 and 2:

| Field | Caret | Highlight | Before (the line box) |
|---|---|---|---|
| 12 pt (small) | 12, 3 | 12, 3 | 12, 4 |
| 13 pt (regular) | 13, 3 | 13, 3 | 14, 4 |
| 14 pt (large) | 14, 3 | 14, 3 | 15, 5 |
| 13 pt, text area | 13, 3 | 13, 3 | 14, 4 |

Over several lines (a text area holding a paragraph that wraps, a blank line and a last line; and
one whose first line mixes Latin and Hebrew, so that a selection from inside the Hebrew holds two
boxes on that line), the highlighted rows run without a gap from the first line's caret top to the
last selected line's caret bottom, within a hundredth of a pixel, whether the selection ends at a
line's start, starts on the blank line, or covers everything.

## A press under the text

A press in the empty space under the last line of a text area puts the caret at the end of the
text, wherever the pointer is along the line. A drag from there selects from the end, a drag down
into it selects to the end, and a double click there takes the last word (T901).

Read on 2026-12-23 on macOS 27.2.1 from AppKit itself: a text view in no window, with 20 pt of
padding, was asked with its public `characterIndexForInsertion(at:)` for points at four places
along the line. Then, in the macOS test VM (macOS 27.0.1), a text view in a window was handed
presses and drags as mouse events, through its own `mouseDown`: under the text, at the left, at the
right and just under the last line, a press went to the end; a drag from there to the text's start,
and one from the start down to there, took the whole text; a double click took the last word. Both
layout managers did the same.

| The point is | The text view with the older layout manager | With the newer one |
|---|---|---|
| under the last line, in the padding or further down | the end of the text | the end of the text |
| the same, right-to-left text | the end of the text | the end of the text |
| the same, a line break at the text's end | after the line break, on the empty last line | the same |
| on the last line | the nearest character | the nearest character |
| above the first line, in the padding | the start of the text | the end of the text |

Public reports on browsers' text areas say the same of a press under the text, on Linux and on
macOS: it is a press at the very end
([WebKit 28154](https://bugs.webkit.org/show_bug.cgi?id=28154),
[WebKit 86423](https://bugs.webkit.org/show_bug.cgi?id=86423)).

Ours differs above the first line: a press there goes to the nearest character of the first line,
as before. Only the padding is there, a few points tall, so such a press is most often one meant
for the first line. The second report asks browsers on macOS for just that.

The renderer's change is `patches/rune/press-under-the-text.patch`, in the one function
that every press, drag and drop into a field asks. It is for editable text. Text that is only
selectable, and a field whose app gives the renderer its own line boxes, are as before. The check
is `packages/components/test/text_foot.py`.

## Why the renderer needed a change

The renderer's smooth caret was a cosine pulse: opacity between 0.15 and 1, never off, no hold.
It cannot draw macOS's curve. Over one cycle after a key (seconds after the key; macOS opacity;
the cosine pulse with a 1 s period):

| t (s) | macOS | cosine pulse |
|---|---|---|
| 0.00 | 1.00 | 1.00 |
| 0.25 | 1.00 | 0.57 |
| 0.50 | 1.00 | 0.15 |
| 0.65 | 1.00 | 0.33 |
| 0.70 | 0.75 | 0.44 |
| 0.75 | 0.50 | 0.57 |
| 0.80 | 0.00 | 0.71 |
| 0.90 | 0.00 | 0.92 |
| 1.00 | 0.00 | 1.00 |
| 1.05 | 0.25 | 0.98 |
| 1.10 | 0.50 | 0.92 |
| 1.15 | 0.75 | 0.82 |
| 1.20 | 1.00 | 0.71 |
| 1.40 | 1.00 | 0.23 |

The pulse is dim when macOS is solid and visible when macOS is hidden: the eye tells them apart at
once. Our fork of the renderer gained a caret cycle given as on, fade-out, off and fade-in
durations with a number of held steps per fade (one wake-up per step, so it costs what a hard
blink costs), and a caret height given as a share of the line box (its default trims 10 % at the
top and bottom).

## What kit draws

Every text field (`input`: `TextInput`, `TextArea`, the canvas's filter field, the Rust
interface's `input`) draws the caret the tokens describe; nothing in an app sets it.

- 2 pt wide, 1 pt radius (fully round ends; macOS's 1.1 on a 2 pt bar rounds the same), as
  tall as the line box, which in a text field is the font's own line (13 pt Inter: 16 pt, 13
  above and 3 below the baseline), as AppKit draws it ("Height" above; T207).
- Solid while typing and for 650 ms after any key, click or caret move; then fade out in four
  held steps over 150 ms, hidden 200 ms, fade in the same way, solid 500 ms, once a second.
- Hidden while text is selected and while the window is not focused (the renderer already did).
- Ink: the accent, as macOS draws it (the owner's choice; `--caret-ink: var(--color-accent)`).
  A field's own `caret-*` class (an invalid field's danger caret) still wins.
- A system that asks for a caret that does not blink, or for reduced motion, gets a solid caret.
- In the canvas (Components / Text input / "Text caret": a field of each size and a text area;
  and a field magnified eight times), click a field to see the caret: a field takes focus there
  only from a click. Components / Text area / "Text area: line height, before and now" puts a
  text area on the control's line (13 on 18) beside one on the field's line (13 on 16), at each
  size: click one and press Command-A to see a selection over several lines. An entry cannot
  start with text selected: the renderer draws a field's selection only while the field has focus
  (its editor's `focused`), and kit gives an input no starting selection; showing one at rest would
  take a starting selection on the input element (the backend sets the editor's anchor and focus
  when it creates it) and a renderer setting that draws a field's selection without focus, for
  previews.
- Not built: macOS's 250 ms fade when the caret first appears (focus, the window becoming key, a
  selection collapsing). It is an entrance animation, which the design rules leave out unless the
  owner asks for it.

The core holds the caret as a plain description (`kit_core::theme::caret()`, read from the
tokens); the renderer backend maps it to the renderer. The same caret is drawn on Linux and macOS.

### Between the whole scales (T909)

At 1.25, 1.5 and 1.75 a line's height is seldom a whole number of screen pixels.

- **The caret's width** is drawn in whole pixels: 3 at 1.25 and at 1.5, 4 at 1.75. Three pixels cannot be
  centered on a pixel's edge, so at 1.25 and 1.5 the caret's middle is half a pixel from the place where
  a highlight begins. That is as near as whole pixels come, and is kept.
- **Where a line is drawn** follows the renderer's rounding. The font's ascent and descent are whole
  pixels, and so are each line's top in its paragraph and each paragraph's top. A line with text takes in
  its letters where they reach past it, so it may be a pixel taller than a blank one. The caret and the
  highlight are moved alike. The check computes these places (`drawn_lines`) and holds the caret to them as
  closely as at a whole scale.
  Only the text areas' lines are checked there (`--between`, in light). The other checks of
  `caret_height.py` compute their places from points, so they are right at whole scales only.
- **A selection over several lines** showed a light stripe, one pixel tall, beside a blank line: the two
  lines' boxes were half a pixel apart, which rounds to a whole one. Seen in large text areas at 1.25 and
  1.5 and in small ones at 1.5 and 1.75. `patches/rune/selection-lines-touch.patch` has the upper
  line reach the lower.

## How it is checked

- `crates/core/tests/caret.rs`: the tokens give the measured caret, and the cycle's opacity at the
  times AppKit's was sampled.
- `packages/components/test/behaviour.sh` (`caret.*`): types into a real field in the headless
  session and takes pictures of the field through the inspect interface (`snapshot`), about one
  every 2 to 5 ms for three seconds after the last key. It checks that the caret is solid in every
  picture taken while typing; that it is 2 pt wide (summed coverage 2.0), as tall as the extent says (the regular field's line box, read from `scale.ts`), with end rows lighter than the middle (round ends); that every picture's opacity is one
  the cycle takes in the window the picture was taken in (widened by 0.1 s, so a slow machine
  loosens the check and never fails it); that some pictures show in-between levels; and that it
  hides. Its height there is 16 pt (the line box, see "Height"). On Linux it drew, after the last key: 0.75, 0.5, 0.25 at 37.5 ms steps, hidden for
  236 ms, the same steps back, solid for 537 ms, a period of 1.000 s, as measured on macOS.
- `packages/components/test/caret_height.py` (the behaviour suite's `caret` group): in a field
  of each size (12, 13, 14 pt) and in text areas, on the first line and the second, at the
  session's scale (run at 1 and 2), reads from a picture the caret's top and bottom and fails
  where either is more than a third of a device pixel from the line box's (since T207; from T048
  it held them to AppKit's place against the foot of an H within half a point, which it now
  reports beside ours). An empty field and a caret on a blank line must land on the same rows as
  in the same field with text. It also checks the caret's width, and the selection ("Selection"):
  in every field, light and dark, the highlight's top and bottom are the caret's within a quarter
  point (half a device pixel more where the line box lies between pixels); over several lines
  (all, ending at a line's start, from a blank line, and across a line of two boxes) no row
  between the first line's caret top and the last line's caret bottom is unpainted, and those are
  its ends. In text areas of four lines at 12, 13 and 14 pt the caret on each line stands on that
  line's box, and a selection of everything is exactly the line boxes, with no row unpainted or
  painted twice. The pictures are kept beside the CI logs (`caret-selection`).
- The renderer's own unit tests for the cycle (in our fork) were type-checked; they were not run
  (the test build needs more memory than the build machine has to spare).

The renderer's inspect socket has a virtual clock, but in kit's app host advancing it did not move
the clock the caret blinks by (that clock kept following wall time), so the check reads wall time
with the tolerance above instead.

## Differences from macOS that remain

- Reduced motion: macOS keeps its caret blinking (inferred above); ours turns solid, as the
  renderer always has. Kept, since our rule is that reduced motion stops what moves on its own.
- Long idle: the renderer rests the caret solid after 60 s without activity, to stop waking the
  machine; macOS keeps blinking.
- The renderer's macOS backend does not yet read macOS's "caret that does not blink" accessibility
  preference; it reads the blink period defaults only.
- Where two selected lines meet, each line's highlight is a rounded rectangle, so their corners
  leave notches; AppKit's bands join square. Building it: in the renderer's field selection
  (`push_field_selection`), square a line's top corners where the line above is selected over
  them and its bottom corners where the line below is, which needs per-corner radii on the
  highlight's rectangle (about 20 lines in the fork, a patch for the coordinator).
- A line whose selection runs past its end (its line break, or a wrap) is highlighted by AppKit to
  the text area's edge (the left edge in a right-to-left paragraph); kit's ends at the line's last
  character. Building it: in the same function, widen such a line's rectangle to the field's
  content box, which the function would be given (about 15 lines in the fork).
- Where the renderer puts the baseline in a line box: half the leading plus the font's ascender,
  rounded to the device pixel (12.73 pt in a 16 pt line at 13 pt, so 13 at scale 1 and 12.5 at
  scale 2); AppKit puts it at the rounded ascender (13). At scale 2 our text stands half a point
  higher in its line. Not chased ("Selection").
