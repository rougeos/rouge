# Icons at scale 1

An external display at scale 1 draws a 14 px icon with 14 device pixels, so the edges of most strokes fall between pixels and show as partial coverage: the icon looks soft. One answer is to fit the icon to the pixel grid as it is rasterised (move the edges of horizontal and vertical strokes onto whole pixels, as hinted fonts do). Our reference does not: macOS draws its own symbols soft at 1x, with no fitting.

We do, by the owner's choice of 2026-12-24: at scale 1 the stems of an icon of up to 16 px have their edges on whole pixels, and a line on the icon's center stays centered, and soft. A larger icon, and any icon at another scale, is drawn as it is. "How it is built" below says where and what it costs; the rest of the page is what the choice was made from.

## Method

`kit/tests/bench/appkit/symbols.swift`, run in the macOS test VM, whose display is itself at 1x (1920×1200, backing scale 1.0). It draws 14 SF Symbols through `NSImage(systemSymbolName:)` at the regular weight, at 13, 14 and 16 pt, into bitmaps at scale 1 and 2, each placed on whole points as a control places it, and reads the alpha:

- **crisp:** of the pixels the ink touches (alpha above 10%), the share at least 90% opaque;
- **fitted:** of the places along each pixel row where the coverage changes class (clear, partial, opaque), the share that go straight from clear to opaque or back: a vertical edge on the pixel grid.

A fitted renderer would show fitted shares near 1 at 1x for symbols made of straight strokes (plus, folder, calendar, sidebar), and higher crisp shares at 1x than at 2x for them. Neither happens.

## Figures

| Symbol | 14 pt @1x crisp / fitted | 14 pt @2x | 16 pt @1x | 16 pt @2x |
|---|---|---|---|---|
| plus | 0.45 / 0.22 | 0.64 / 0.27 | 0.35 / 0.04 | 0.49 / 0.00 |
| xmark | 0.30 / 0.00 | 0.51 / 0.00 | 0.17 / 0.00 | 0.53 / 0.00 |
| checkmark | 0.23 / 0.06 | 0.56 / 0.03 | 0.29 / 0.03 | 0.55 / 0.03 |
| folder | 0.32 / 0.17 | 0.53 / 0.23 | 0.24 / 0.16 | 0.56 / 0.22 |
| folder.fill | 0.73 / 0.24 | 0.87 / 0.48 | 0.79 / 0.22 | 0.88 / 0.23 |
| calendar | 0.36 / 0.12 | 0.67 / 0.15 | 0.42 / 0.15 | 0.60 / 0.12 |
| square.and.arrow.up | 0.31 / 0.21 | 0.55 / 0.14 | 0.23 / 0.09 | 0.51 / 0.07 |
| square.and.arrow.up.fill | 0.70 / 0.15 | 0.87 / 0.19 | 0.72 / 0.12 | 0.84 / 0.09 |
| doc.on.doc | 0.25 / 0.17 | 0.52 / 0.11 | 0.33 / 0.21 | 0.56 / 0.14 |
| doc.on.doc.fill | 0.62 / 0.20 | 0.79 / 0.16 | 0.64 / 0.20 | 0.79 / 0.06 |
| trash | 0.09 / 0.01 | 0.48 / 0.08 | 0.25 / 0.21 | 0.50 / 0.11 |
| star | 0.14 / 0.04 | 0.43 / 0.03 | 0.30 / 0.08 | 0.48 / 0.06 |
| magnifyingglass | 0.22 / 0.04 | 0.52 / 0.03 | 0.37 / 0.11 | 0.56 / 0.05 |
| sidebar.left | 0.27 / 0.23 | 0.58 / 0.16 | 0.33 / 0.21 | 0.49 / 0.07 |

Outline symbols at 1x are 0.09 to 0.45 crisp, against 0.43 to 0.67 at 2x; fitted shares at 1x are no higher than at 2x. The filled variants score higher only because more of their area is interior.

The digit maps show the same thing directly (alpha by tenths, `.` clear). The plus at 14 pt: its vertical stem covers two pixel columns, one at 90% and one at 20%, and its bar covers two rows, 90% over 10 to 20%:

```
  .....10.....
  .....92.....
  .....92.....
  .....92.....
  .....92.....
  122229422220
  899999999991
  .....92.....
```

At 16 pt the stem spreads over three columns (20%, 90%, 10%). The folder's and the calendar's right edges at 14 pt are split 40/60 and 50/50 between two columns; only the edges that fall on a whole point are sharp.

## Stroke widths

- SF Symbols, regular weight, read from the maps: about 1.1 px at 14 pt and 1.2 px at 16 pt.
- Ours: Lucide outlines on a 24 grid at the controls' stroke of 1.75 units (`components.md`): 1.02 px at 14 px, 1.17 px at 16 px. The filled twins are built from Lucide's 2-unit stroke, so their details (gaps, the strokes that stay strokes) are 1.17 px at 14 px.
- At 14 px a Lucide unit is 0.583 px, so whole-unit coordinates do not land on pixel or half-pixel lines; a stroke width alone cannot make Lucide's strokes sharp at 14 or 16 px (only at 12, 24 or 48 px).

## Ours against a reference rasteriser

Our icons are compared with the same SVGs rasterised by resvg, at both scales (`packages/components/test/icons-vs-resvg.mjs`, 38 icons): the largest shift of the ink's centre is 0.25 device px at scale 1 and 0.4 at scale 2, and the mean per-pixel difference 0.04. So our icons at scale 1, before they were fitted, were as soft as the geometry makes them, no softer, and about as soft as macOS's own symbols. The comparison is made with `KIT_ICON_FIT=0`.

## Decision

First (2026-12-16): no pixel fitting, in the renderer or by changing the stroke, since macOS is our reference (D63) and draws its symbols soft at 1x, and a thinner stroke would change the look at scale 2. Being crisper than the reference at scale 1 was put to the owner with these figures.

The owner's answer (T034, 2026-12-16): "Fit them: crisper than the reference". On a display at scale 1, an icon's stems and edges land on whole pixels; scale 2 and above do not change. The way to fit them was chosen from the comparison below (T041).

The owner's choice, of the seven rows (T041, 2026-12-24): "Yes for centered lines kept, soft. But let's schedule some testing on a real 1x screen at some point so that I can confirm that it's really the best approach. We can always switch to option 1 later if it turns out not to be amazing." For that comparison, `KIT_ICON_FIT=0` starts an app with its icons as they were.

## Fitting: today's icons and the candidates (T041)

The model, the scripts that measured it and the canvas entries that compared the rows were taken out of the tree when the rule was built. They are on the branch `kit/t041-center`, under the names given here.

### What is measured

- **crisp**, as above: of the pixels the ink touches (above 10 %), the share at least 90 % opaque.
- **stem edges on the grid**: of the edges of straight stems (horizontal or vertical runs), the share that fall within 0.05 px of a pixel edge.

The figures for the whole set come from a model of the drawing (`packages/components/src/icon-fit.ts`: the path flattened, stroked with round caps and joins, coverage from 8 × 8 samples a pixel; `test/icons-at-1x.ts`). The figures for a dozen icons come from the renderer's own pixels: the "As drawn" rows of the canvas entries, rendered at scale 1 and read by `test/icons-at-1x-drawn.mjs`. The two agree pixel by pixel to a mean difference of 0.002 to 0.054 (median 0.014), but the model draws stroke ends and round corners a little opaquer: a 1 px stroke's round end reads 0.9 in the model and 0.5 on screen. So the model's crisp shares are higher than the drawn ones for fitted outlines, by 0.1 to 0.2 (plus at 16 px: 1.00 against 0.83; folder 0.75 against 0.58). Where the two differ, the drawn figures below are the ones to trust; the check's tolerance (0.15) failed on those outlines, and its threshold for fitted straight-stem icons (0.7 crisp) is not met on drawn pixels (0.55 to 0.83).

### Today

The whole set (2197 outline icons, 92 filled twins), model, median crisp share at the sizes the controls use (`icon-fit-cases.ts` lists where each size is used):

| Size, stroke | Line (px) | Outline | Filled | Stem edges on the grid (outline) |
|---|---|---|---|---|
| 16 px, 1.75 units | 1.17 | 0.13 | 0.63 | 0.00 |
| 14 px, 1.75 units | 1.02 | 0.11 | 0.56 | 0.07 |
| 12 px, 1.75 units | 0.88 | 0.07 | 0.59 | 0.00 |

No straight stem edge of an outline lands on a pixel edge at 16 or 12 px, and 7 % do at 14 px: Lucide's grid unit is 0.583 px at 14 px and 0.667 px at 16 px, so whole-unit coordinates miss the pixel grid.

### The candidates

1. **Whole-pixel stroke**: the stroke rounded to a whole number of pixels (1 px at these sizes), nothing moved.
2. **Fitted stems**: the whole-pixel stroke, and every coordinate where a straight stem runs or a curve turns back moved to the nearest place where the stroke's edges fall on pixel edges (a 1 px stroke centred on a half pixel; a filled shape's edge on a whole pixel); every other point moved in proportion between the fitted coordinates around it, one axis at a time, as a font's auto-hinter does. A shape stretches or shrinks by at most half a pixel between two stems.
3. **Mixed**: fitted stems for an outline that has a straight stem (1872 of the 2197) and for every filled twin; today's drawing for an outline made only of curves and diagonals (a circle, a star, a check, an x), which the whole-pixel stroke thins and fitting cannot sharpen.

Three more, which keep the lines on an icon's center centered, are in "Centered lines" below.

On the renderer's own pixels at scale 1 (median crisp share of the dozen compared icons; the filled twins are 9 of them):

| | 16 px outline | 16 px filled | 14 px outline | 14 px filled | 12 px outline | 12 px filled |
|---|---|---|---|---|---|---|
| Today | 0.25 | 0.73 | 0.06 | 0.67 | 0.00 | 0.69 |
| Whole-pixel stroke | 0.00 | 0.73 | 0.01 | 0.67 | 0.04 | 0.69 |
| Fitted stems | 0.35 | 0.91 | 0.39 | 0.92 | 0.36 | 0.93 |

Per icon, drawn, today → fitted, at 16 px: plus 0.00 → 0.83, panel-left 0.02 → 0.75, calendar 0.05 → 0.71, trash 0.36 → 0.66, file 0.42 → 0.59, folder 0.35 → 0.58, house 0.04 → 0.40; but circle 0.27 → 0.00, star 0.27 → 0.00, message-circle 0.23 → 0.00, search 0.22 → 0.03. At 14 and 12 px the same pattern (plus 0.79 and 0.76 fitted; folder 0.57 and 0.55; circle 0.09 → 0.00 at 14 px). Mixed keeps the gains and drops the losses: it is the fitted figure for every icon with a stem and today's for the rest (16 px circle 0.27, search 0.22). The whole-set model gives the same order: outline median 0.51 to 0.53 fitted against 0.07 to 0.13 today, filled 0.77 to 0.81 against 0.56 to 0.63.

What each gives up:
- **Whole-pixel stroke** changes the line's weight (1.17 px to 1 px at 16 px, 0.88 to 1 at 12 px) and is no crisper: rejected on the figures.
- **Fitted stems** moves points by up to half a pixel, so proportions shift a little (the trash's inner bars, the calendar's rings), and thins round outlines (1.17 to 1 px at 16 px) while making them softer.
- **Mixed** draws two families at different weights side by side at 16 px (a fitted 1 px folder beside a 1.17 px circle); at 14 px the weights are the same (1.02 against 1).

### Centered lines

The owner, 2026-12-22, on the comparison seen as a 1x display: "A problem of the fitted appraoch is that for icons like the + button that are centered, the fitted version is off of center."

It is a matter of parity. An icon's center line (12 of Lucide's 24 units) falls on a pixel edge at 16, 14 and 12 px alike. A 1 px line is sharp only when it fills one pixel column, and one column cannot have a pixel edge as its middle. So in a box of an even number of pixels a 1 px line is either sharp or centered, never both. Fitted stems puts its center on a half pixel: the plus's upright fills the column right of the center, and its bar the row below.

#### The candidates

Three more rows, after mixed. Each places stems symmetrically: a stem exactly between two places goes away from the center, and stems are placed from the center outward, so a mirror-symmetric icon stays symmetric. Fitted stems rounds such a stem up on both sides and places stems from left to right.

1. **Centered lines kept, soft**: mixed, but a straight run on a center line (within 0.1 unit of 12, on either axis) is not moved and keeps today's width. It stays as centered and as soft as today; every other stem is fitted. The center is a fixed point of the fitting.
2. **Centered lines kept, 2 px**: the same, but the run on the center line is drawn 2 px wide. Its edges then fall on the pixel edges either side of the center: centered and sharp, and heavier than the 1 px lines beside it.
3. **Fitted, 2 px lines** (added at the owner's request: "Could we try an option where we fit the icons but add a 2px stroke?"): every outline stroke 2 px wide, the icons with a straight stem fitted as fitted stems, placed symmetrically; the icons made only of curves and diagonals at 2 px and not moved, so the set has one weight. With an even width the rule puts a stem's center on a whole pixel, so a line on the center line stays where it is at 16, 14 and 12 px without a rule of its own. The filled twins are drawn as in fitted stems: their edges on whole pixels, their inner details (the cut-out plus of square-plus, the trash's slots) as fitted, neither widened nor narrowed.

In 714 of the 2197 outline icons a straight run lies on a center line. In 136 of them (135 at 12 px) that run shares its subpath with another straight stem: house, inbox, dollar-sign, reply, text-cursor, among others. There the two centered candidates cut the subpath where the run starts and ends, so only the run changes width and the pieces meet with round ends. Widening the whole subpath was tried first and broke symmetry: Lucide draws some symmetric icons with the center run in one half's subpath and the other half on its own (text-cursor, hands-folded, zodiac-aries), so one half got the wider stroke.

#### Symmetry and the center of mass

Model, whole set, outline icons at the controls' stroke. "Symmetric" means every pixel's coverage within one sample of the model (1/64) of its mirror's. The counts are of the icons symmetric today (left-right / top-bottom) that stay so. The shift is that of the ink's center of mass from the icon's center, along the axis of symmetry, over those same icons, in device pixels: median and worst.

| | 16 px: kept | shift, median / worst | 14 px: kept | shift | 12 px: kept | shift |
|---|---|---|---|---|---|---|
| Symmetric today | 599 / 378 | | 601 / 369 | | 591 / 375 | |
| Today | 599 / 378 | 0.00 / 0.01 | 601 / 369 | 0.00 / 0.01 | 591 / 375 | 0.00 / 0.03 |
| Whole-pixel stroke | 584 / 367 | 0.00 / 0.05 | 584 / 366 | 0.00 / 0.06 | 581 / 370 | 0.00 / 0.01 |
| Fitted stems | 108 / 60 | 0.19 / 0.85 | 341 / 181 | 0.00 / 0.50 | 89 / 65 | 0.27 / 0.58 |
| Mixed | 166 / 112 | 0.14 / 0.85 | 369 / 219 | 0.00 / 0.50 | 166 / 117 | 0.18 / 0.58 |
| Centered lines kept, soft | 588 / 375 | 0.00 / 0.01 | 588 / 364 | 0.00 / 0.01 | 584 / 372 | 0.00 / 0.03 |
| Centered lines kept, 2 px | 587 / 376 | 0.00 / 0.01 | 585 / 362 | 0.00 / 0.01 | 582 / 373 | 0.00 / 0.03 |
| Fitted, 2 px lines | 589 / 374 | 0.00 / 0.13 | 589 / 366 | 0.00 / 0.16 | 582 / 373 | 0.00 / 0.00 |

- The three new rows keep 98 to 99 % of the symmetric icons, and every one of them within 8 samples (1/8) of its mirror, but two at 14 px in the 2 px row. The few that miss the one-sample test are icons whose two halves Lucide draws a little differently (a cubic on one side and an arc on the other, 3.99 against 3.991): today's drawing hides the difference under one sample and fitting can bring it out.
- The filled twins (93): 30 / 19, 31 / 19 and 32 / 19 are symmetric today at 16, 14 and 12 px. The two centered rows keep all of them; fitted stems, mixed and the 2 px row (whose twins are drawn as fitted stems) keep 25 / 16, 20 / 15 and 5 / 9, with shifts up to 0.53 px.
- The 2 px row placed as fitted stems places (ties always up, left to right) would keep only 576 / 366, 495 / 324 and 222 / 151, with shifts up to 0.29, 0.50 and 0.56 px: at 12 px a unit is half a pixel, so many ends fall exactly between two. That is why the row is placed symmetrically.
- The same symmetric placement would remove the tie-rounding shifts of fitted stems and mixed, but not the half pixel of a 1 px line on the center. Those two rows are left as the owner first saw them.

On the renderer's own pixels (the strip entries at scale 1), the plus, which mixed and fitted stems treat alike:

| | 16 px | 14 px | 12 px |
|---|---|---|---|
| Today | columns 7 and 8 at 59 % and 58 % | 6 and 7 at 51 % | 5 and 6 at 44 % |
| Whole-pixel stroke | 7 and 8 at 50 % | 6 and 7 at 50 % | 5 and 6 at 50 % |
| Fitted stems, mixed | column 8 at 100 %; center of mass 0.24 px right and down | 7 at 100 %; 0.24 px | 6 at 100 %; 0.50 px |
| Centered lines kept, soft | 7 and 8 at 59 % and 58 % | 6 and 7 at 51 % | 5 and 6 at 44 % |
| Centered lines kept, 2 px | 7 and 8 at 100 % | 6 and 7 at 100 % | 5 and 6 at 100 % |
| Fitted, 2 px lines | 7 and 8 at 100 % | 6 and 7 at 100 % | 5 and 6 at 100 % |

The bar lights the same rows as the stem lights columns. Drawn, in fitted stems and mixed the minus is half a pixel low at every size, and equal, divide, menu, square-plus, circle-plus and (left to right) the calendar are off center at one size or more, by 0.11 to 0.50 px. In the three new rows each of these is within 0.01 px of the center, but the 2 px row's circle-plus (0.04 to 0.07 px; today's is 0.00 to 0.12, the renderer's own circle). The chevrons, the x and the check have no straight stem, so mixed and the two rows built on it leave them as today.

#### Crispness, weight and crowding

Model, whole set, median crisp share (outline / filled):

| | 16 px | 14 px | 12 px |
|---|---|---|---|
| Mixed | 0.51 / 0.81 | 0.53 / 0.80 | 0.53 / 0.78 |
| Centered lines kept, soft | 0.45 / 0.81 | 0.46 / 0.80 | 0.47 / 0.76 |
| Centered lines kept, 2 px | 0.51 / 0.81 | 0.53 / 0.80 | 0.53 / 0.76 |
| Fitted, 2 px lines | 0.65 / 0.81 | 0.65 / 0.80 | 0.67 / 0.78 |

The weight of a line, as a share of the icon's size: today 1.75 of 24 units, 7.3 % at every size (1.17 px at 16, 1.02 at 14, 0.88 at 12); a 2 px line is 12.5 % at 16, 14.3 % at 14 and 16.7 % at 12, so 1.7, 2.0 and 2.3 times today's. At scale 2 the same icon keeps today's weight (2.33, 2.04 and 1.75 px on 32, 28 and 24 pixels), so with 2 px lines an icon is about twice as heavy on a display at scale 1 as on one at scale 2.

Two parallel straight stems with less than one clear pixel between their strokes (icons of the set, 16 / 14 / 12 px): today 10 / 10 / 8; fitted stems and mixed 1 / 6 / 10; centered soft 1 / 10 / 12; centered 2 px 1 / 10 / 12; fitted with 2 px lines 299 / 500 / 632. Placed as fitted stems places, the 2 px row would crowd 300 / 480 / 665. Among the icons the controls use, trash, server, file-text, layout-grid and credit-card merge at every size, and archive at 14 and 12; they are in the strip.

#### What each gives up

- **Centered lines kept, soft**: the line on the center is as soft as today (two half-tone columns), beside lines that are now sharp, so a plus or a minus is the softest icon of a fitted toolbar. It is also a little heavier than the 1 px lines at 16 px (1.17 px) and lighter at 12 (0.88). Of the stem edges, 0.90 land on the pixel grid instead of 1.00.
- **Centered lines kept, 2 px**: sharp and centered, but one icon holds two weights: the circle-plus's plus is twice its circle, an arrow's shaft twice its head. At 12 px a 2 px line is a sixth of the icon.
- **Fitted, 2 px lines**: one weight, sharp and centered, but about twice as heavy at scale 1 as at scale 2, and dense icons close up (the counts above). Its curves and diagonals at 2 px are not fitted: heavier, and as soft at their edges as today.

#### Not built: an odd box

An icon drawn in a box of an odd number of pixels (15 in 16) centers a 1 px line in the icon. But the icon is then half a pixel off in any control of even size (every control height is even: 20, 24, 28), so it only moves the problem from the line to the icon, unless control sizes change.

#### What others do

From a research agent's reading of the makers' guidelines and of the artwork itself, 2026-12-22. SAW: it opened the drawing and read the coordinates; READ: stated in the maker's guideline. Coordinates in pixels from the top left. "Not confirmed" where neither was found.

| System | Sizes drawn | Stroke at the smallest size | A centered line | Fitted when | How known |
|---|---|---|---|---|---|
| Segoe Fluent Icons (font v1.56) | one outline set on a 16 px grid; the maker says use at 16, 20, 24, 32, 40, 48, 64 | 1 px | odd live area, shifted half a pixel: Add's bar in column 7 (x 7 to 8), arms 1 to 14, center (7.5, 7.5); Cancel also at 7.5; ChevronDown not shifted (point at x 8) | design time only: 0 of 1638 glyphs carry TrueType instructions | SAW (font parsed); size note READ |
| Segoe MDL2 Assets | not confirmed | not confirmed | not confirmed | not confirmed | |
| Fluent UI System Icons (v1.1.348) | separate drawings at 12, 16, 20, 24, 28, 32, 48 | 1 px at 12, 16, 20; 1.5 at 24 and 28 | centered and left soft: add_16_regular's bar at x 7.5 to 8.5; add_24 at 11.25 to 12.75 | design time | SAW |
| Material Icons (older set) | 24 (20 scaled) | 2 dp | 2 px line, centered: Add x 11 to 13 | design time | READ ("X and Y coordinates are integers", 2 dp strokes), SAW |
| Material Symbols | variable optical size 20 to 48 | 1.5 px at 20 | 20 px: left soft (9.25 to 10.75); 24 px: 2 px line at 11 to 13 | design time | SAW |
| GNOME Adwaita symbolic | 16 | 2 px | 2 px line, centered: list-add x 7 to 9, arms 1 to 15 | design time | READ ("2px strokes", "align all shapes to the pixel grid"), SAW |
| KDE Breeze | separate 16 and 22 | 1 px | odd live area, shifted: 16 px list-add bars at x 7 to 8 and y 8 to 9, center (7.5, 8.5); 22 px: center (10.5, 11.5) | design time | READ ("pixel-perfect"), SAW |
| Carbon (IBM) | 32 master, some 16 drawings | 2 at 32, so 1 scaled to 16 | left soft at 16 (7.5 to 8.5) | design time | READ, SAW |
| Primer Octicons | separate 16 and 24 | 1.5 px | off center by a quarter pixel: plus-16's bar at x 7 to 8.5 | design time | READ ("1.5px", outer edges on pixel boundaries), SAW |
| Codicons | 16 | 1 px | odd live area, shifted: add's bar x 7 to 8, arms 1 to 14; close and chevron-down not shifted | design time | SAW; rule not confirmed |
| Lucide / Feather / Tabler | 24 only | 2 px | 2 px line at 11 to 13, sharp at 24; scaled to 16 it is about 1.33 px and soft | design time | READ (Lucide), SAW |
| Phosphor | one 256-unit drawing | 1 px at 16 | left soft (7.5 to 8.5 at 16) | design time | SAW |
| SF Symbols | vector, 9 weights, 3 scales | not confirmed from Apple's text | not confirmed from Apple's text (our own measurement: soft, nothing fitted, at 1x and 2x) | | READ (the guidelines say nothing on the pixel grid) |
| Mac OS X before high-density displays | hand-drawn 16 px versions | not confirmed | a separate drawing per size | design time | READ (2008 guidelines, through a mirror) |
| Haiku's vector icons | one 64 grid | | each vertex can be rounded to a whole pixel | draw time, per shape | SAW (source) |
| WPF guidelines / SVG crispEdges | | | | draw time, opt-in | READ |

The four answers in practice:

1. **A 2 px line on an even grid** (Adwaita at 16; Material Icons, Lucide, Feather and Tabler at 24; Carbon at 32): sharp and exactly centered. The cost is weight, and it is soft again at any size but the one drawn. Our **Fitted, 2 px lines** is this answer; **Centered lines kept, 2 px** gives it to the center lines only, which none of the systems above does within one icon.
2. **A 1 px line shifted half a pixel** (Segoe Fluent Icons, Codicons, Breeze): sharp and light, half a pixel off center in its box. Not applied evenly even within one set: Segoe and Codicons shift the plus and not the chevron; Breeze shifts left at 16 and down vertically. Our **Fitted stems** is this answer, and **Mixed** is it as Segoe and Codicons apply it (the plus shifted, the chevron not).
3. **Centered and left soft** (Fluent System Icons, Material Symbols at 20, Carbon's scaled 16s, Phosphor, Lucide below 24, SF Symbols by our measurement). Our **Today**, **Whole-pixel stroke** (its 1 px plus is Fluent System Icons', Carbon's and Phosphor's at 16: 7.5 to 8.5) and **Centered lines kept, soft** for its center lines.
4. **A 1.5 px line with one edge on the grid** (Octicons): one sharp column and a half-tone one, a quarter pixel off center. None of our rows.

Separate drawings per size help only if each drawing is itself fitted: Fluent draws seven sizes and still centers on a half pixel. Fitting when drawn is rare: Haiku's per-shape rounding and WPF's guidelines were the only ones found, and rounding a 1 px centered line still has to pick a side, so it is answer 2 done automatically. Not confirmed: Segoe MDL2 Assets; how SF Symbols are rasterized, beyond our own measurement; the written rules of Codicons, Phosphor and Tabler; any pixel snapping of icons in GTK or a browser (none found).

The figures come from `packages/components/test/icons-at-1x-center.ts` (symmetry, center of mass, crowding) and `test/icons-at-1x.ts --all` (crisp shares), both on the model; the plus and the other strip icons from the renderer's pixels at scale 1. The model's known gap holds: it draws a 1 px stroke's round ends a little more opaque than the renderer does, so its crisp shares for fitted 1 px outlines read 0.1 to 0.2 high; at 2 px the two agree (plus at 16 px: 0.82 drawn and modeled).

### How it is built

Fitted when it is drawn, not made ahead. Fitted drawings in the icon package would have been about 1 MB more, for three sizes only, and a component would have had to know the display's scale.

- **The rule** is `crates/core/src/icon_fit.rs`: a glyph, a size in device pixels and a stroke give the paths to draw, or nothing where the icon is left as it is. It is the comparison's "Centered lines kept, soft": it was compared with the model over the whole set at 13 sizes and strokes, 34,294 drawings, before it was limited to 16 px. A fault of the model was mended first (a curve's turning point written twice was not fitted, in about 100 drawings a size; of the icons compared, only the tip of the house's roof changes). After it, 17 drawings differ, 4 of them at a size the controls use: `folder-search` and `guitar` at 14 px, `receipt-cent` and `receipt-euro` at 12 px. The two disagree by one sample there on whether the icon mirrors itself. It knows no renderer.
- **Where it is asked**: `crates/backend-rune/src/icons.rs` gives it to the renderer with each icon. The renderer asks when it first draws an icon into its atlas at the size of its element, on a display at scale 1, and keeps the result as it keeps any icon: once for an icon, a size and a stroke, and nothing on a frame after it.
- **A stroke of one pixel is drawn as a stroke.** The renderer draws one up to a pixel wide as a hairline, soft along a curve and without its round ends, so a circle was grey and a dot (a server's lights) was gone; the rows "as drawn" of the comparison were made so. A fitted pixel is written a hair wider, which gives the model's pixels. A line on the center that is thinner than a pixel, at 12 px, keeps the drawing it had.
- **What asks**: the `icon` element, wherever it is, and what draws one (a list's rows, an icon in a line of text). Text, app icons and pictures do not, nor do the icons of macOS's own menus.
- **Up to 16 px.** The owner chose from icons of 12, 14 and 16 px. Above them a line's width jumps: at the controls' stroke it is 1.46 px today at 20 and would be 1, and 1.60 at 22 and would be 2. So a larger icon is drawn as today until the owner has seen 18 to 24 px both ways on a real display (T1131). The limit is one constant in the rule (`LARGEST`).
- **Left as they are**: an icon larger than that; an outline with no straight stem; a drawing that is only filled (the Wi-Fi icon, whose parts have two strengths, and the battery drawn to its level); an icon whose size is not a whole number of pixels; one in a rotation loop, or that a transform draws at another size. An icon that moves or turns keeps its fitted drawing, so that its shape does not change as it starts.
- **What it costs**: about 0.09 ms the first time an icon is drawn at a size, half of it the rule. A first frame of 200 different icons took 27 ms against 10 ms without the fit, on a hosted arm64 runner without a graphics card; the frame after it takes the same 4.6 ms either way.
- **The switch**: `KIT_ICON_FIT` is the largest size that is fitted, for a comparison on a real display (`environment.md`): `0` draws every icon as before, and `24` fits those of 18 to 24 px too.
- **The check**: `packages/components/test/icon-fit.mjs`, on the pixels of the entry "Icons at whole pixels".

### The comparison

Each candidate was shown in the canvas, on the branch `kit/t041-center`, two entries a size (one snapshot is at most 1100 points tall). "Icons at 1x: 16 px", "14 px" and "12 px" held the renderer's own drawing of each way at the display's scale, one row a way: a plain strip, then the same icons each in a box of the control's height (28, 24, 20) with its edge and a faint cross two pixels wide on its center, so an icon off center shows. Their pictures made at scale 1 were the ones to judge. "Icons at 1x, enlarged: 16 px", "14 px" and "12 px" held today's pixels from the model, magnified, beside each candidate's, with the share of opaque pixels.
