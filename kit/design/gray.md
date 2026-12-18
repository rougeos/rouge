# Where the gray comes from

The owner's review (T127): "Everything is gray." This note measures it, names the causes, and lists the switches that try other looks. The defaults have not changed; the owner chooses.

## How it was measured

`packages/components/test/gray.mjs` reads a snapshot and, for each large surface of a window (the chrome, the sidebar, the table, the list, the selected row, the search field), prints the share of the picture it covers, its mean color, its Oklch lightness and chroma, and the share of its pixels that are gray: chroma under 0.02 (no visible hue) and lightness between 0.3 and 0.96 (neither text nor white paper). It is a measurement, not a check.

The pictures: the Materials desktop example (two windows over a wallpaper of colored tiles, window material A), and the Files and Messages prototypes on their own (opaque chrome), at scale 1, on the CPU painter.

## What it found

| Surface | Token | Light | Dark | Share |
| --- | --- | --- | --- | --- |
| Window chrome, opaque (sidebar, title bar) | `chrome` | `#ececec`, L 0.94, C 0 | `#2d2c2c`, L 0.30, C 0 | 29 to 36% of a window |
| Window chrome, material A, over the wallpaper | A: `#e3e3e3` at 81%, blur 24, saturation 1.8 | `#ccd1d4` (Files), `#c9c8c5` (Messages); L 0.83 to 0.86, C 0.017; 67 to 83% of its pixels gray | `#596267`, `#4d4b48`; L 0.41 to 0.49 | the same |
| Selected sidebar row (opaque) | `fill-3` | `#cacaca` | `#545454` | one row |
| Selected list or table row without the focus | `fill-2`, `fill-3` | `#b3b3b0` over A, 99% gray | `#656460` | one to three rows |
| Search field | `fill-2` on the chrome | `#dbdbdb` (opaque), `#bbc9cd` (over A) | `#424242` | |
| View switch and other control fills | `fill-2` | `#dddddd` | `#4c4c4c` | |
| Table and list content | `surface-1` | white | `#202020` | 45 to 60% of a window |
| Wallpaper, mean | | `#afb2a9`: many saturated hues whose blur averages to gray | | |

macOS, by comparison (described, not measured from its artwork): its sidebar and title bar are a light, nearly white material that lets the hue of what is behind come through (its vibrancy keeps saturation), the selected row of a focused list is the accent with white text, the selected sidebar row a light neutral fill, and in dark the chrome is deep (near-black, L about 0.2 to 0.25), not a mid gray.

## The four causes

1. **The chrome is a light gray, not white.** `#ececec` opaque, and A washes the backdrop with `#e3e3e3` at 81%: a third of every window is neutral gray at L 0.85 to 0.94. Over a busy wallpaper, the blur averages many hues to gray, and an 81% gray wash leaves little of what hue survives.
2. **Selections are gray fills.** Without the focus, every selected row (and the sidebar's always) is `fill-2` or `fill-3`, a darker gray on a gray chrome: the most visible marks in the window carry no color.
3. **Controls are gray on gray.** The search field, the view switch and the toolbar's buttons are `fill-2` over the gray chrome: gray shapes on a gray ground, with no white to set them off.
4. **In dark, the chrome is a mid gray.** A at L 0.41 to 0.49 reads as gray rather than dark; macOS's dark chrome is deeper. Less gray in dark means deeper and more saturated, not lighter.

## The switches (in the canvas)

- **Window material** (the desktop example's menu bar): D, a lighter material (white at 88%, deeper in dark); E, more of the backdrop's color (white at 70%, saturation 2.4); F, a tint of the accent (warm white at 84%); G, a white wash with vivid color (white at 80%, saturation 2.4); H, the opaque chrome made lighter (`#f6f6f5`, dark `#1f1f1f`, no blur), the proposal for windows without a material. The canvas lists each recipe with its legibility over a white, a mid gray, a black and a saturated backdrop.
- **Selection** (the desktop example, Files, Messages, and "Materials: selection (compare)"): Today; Gray (the fill everywhere); Accent (the accent under the ink of higher contrast while the list has the focus, the gray fill without it); Tint (a soft tint of the accent under the usual text). The sidebar has its own switch.

The window materials measured the same way (Files' chrome over the wallpaper, mean, Oklch L and C, share of gray pixels):

| Material | Light | Dark |
| --- | --- | --- |
| A (today's choice) | `#ccd1d4`, L 0.86, C 0.017, 68% | `#484d50`, L 0.42, C 0.019, 63% |
| D, lighter | `#eaeef0`, L 0.95, C 0.012, 27% | `#272b2d`, L 0.28, C 0.014, 17% |
| E, the backdrop's color | `#d3dee4`, L 0.90, C 0.031, 23% | `#2c3439`, L 0.32, C 0.027, 10% |
| F, a tint of the accent | `#e3e1d0`, L 0.91, C 0.027, 21% | `#403b2d`, L 0.35, C 0.028, 21% |
| G, white wash, vivid | `#dfe7eb`, L 0.92, C 0.021, 51% | `#2a3033`, L 0.30, C 0.020, 14% |

What stays gray under every material: the selected sidebar row, the search field and the view control (still `fill-2` and `fill-3`, gray on the lighter chrome), and the selected row of a list without the focus.

The `accent` selection look (Messages' list, and any list, table or sidebar set to it) drew white text on the accent, 1.9:1 on the yellow; it now takes the ink of higher contrast on the accent (`accent-ink`), whatever the switch.

The rest (control fills, the search field, the table header, separators, the toolbar's icon tone) are proposals with pictures in the T127 report, because their components belong to other tasks.
