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

No pixel fitting, in the renderer or by changing the stroke: macOS is our reference (D63) and draws its symbols soft at 1x, and a thinner stroke would change the look at scale 2. Being crisper than the reference at scale 1 is recorded as an open question for the owner, with these figures.
