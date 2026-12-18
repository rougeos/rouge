# Icons at scale 1

An external display at scale 1 draws a 14 px icon with 14 device pixels, so the edges of most strokes fall between pixels and show as partial coverage: the icon looks soft. One answer is to fit the icon to the pixel grid as it is rasterised (move the edges of horizontal and vertical strokes onto whole pixels, as hinted fonts do). Before deciding, we measured what our reference does: macOS draws its own symbols soft at 1x, with no fitting. We match it, and fit nothing. Whether to be crisper than the reference is an open question for the owner.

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

Our icons are compared with the same SVGs rasterised by resvg, at both scales (`packages/components/test/icons-vs-resvg.mjs`, 38 icons): the largest shift of the ink's centre is 0.25 device px at scale 1 and 0.4 at scale 2, and the mean per-pixel difference 0.04. So our icons at scale 1 are as soft as the geometry makes them, no softer, and about as soft as macOS's own symbols.

## Decision

First (2026-12-16): no pixel fitting, in the renderer or by changing the stroke, since macOS is our reference (D63) and draws its symbols soft at 1x, and a thinner stroke would change the look at scale 2. Being crisper than the reference at scale 1 was put to the owner with these figures.

The owner's answer (T034, 2026-12-16): "Fit them: crisper than the reference". On a display at scale 1, an icon's stems and edges land on whole pixels; scale 2 and above do not change. The way to fit them is chosen from the comparison below (T041).

## Fitting: today's icons and the candidates (T041)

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

### How it could be built, and what each costs

The candidate is chosen first; then where it runs. Either way only displays at scale 1 change: at scale 2 and above an icon is drawn as today.

- **Fitted drawings made ahead** (in the icon package, a fitted path for each icon at 12, 14 and 16 px, chosen when the device scale is 1): no renderer change; three more paths per icon in the bundle (the set's outline path data is about 340 KB, in a 640 KB module; three fitted sizes would add about 1 MB, more if curves are flattened as the model does, unless only the icons an app uses are kept), and the component has to know the device scale and the icon's device size, which today only the renderer knows; a size not made ahead (an icon at 18 px) stays soft.
- **Fitting when the renderer rasterises the icon** (a patch on our fork: the icon atlas already keys each mask by icon, device size and stroke, so fitting runs once per icon and size, then is cached): any size at scale 1, nothing in the bundle, nothing for the component to know; a renderer patch to carry and rebase (the stroker and the icon atlas, in `rune-text`), and the rule (which coordinates are stems) lives in the renderer.

Each candidate is shown in the canvas, Components / Foundations / "Icons at 1x: 16 px", "14 px" and "12 px": today's pixels, magnified, beside each candidate's, with the share of opaque pixels, and below them the renderer's own drawing of each at the display's scale (on a Retina display those rows are at scale 2, so the magnified pictures are the ones to compare).
