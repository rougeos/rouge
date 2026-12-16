# Filled twins for Lucide (and three for Tabler)

Lucide has no filled icons. This folder holds filled twins we drew for the 36 shape concepts of the icon comparison ([../README.md](../README.md)), a lightly corrected variant of three Lucide outlines, and three twins for Tabler icons that have none. They are **our own first drafts**, derived from Lucide's and Tabler's drawings; they are not part of either project.

Status: drafts for the owner's choice of icon set (Q81), 2026-12-15. Nothing here is decided.

| Path | What it holds |
| --- | --- |
| `twins.mjs` | The construction of each Lucide twin (the editable source), and the "adjusted" corrections |
| `tabler.mjs` | The construction of the three Tabler twins (share-2, users, volume) |
| `build.mjs` | Builds every twin with Skia's path operations and writes plain filled SVG paths |
| `svg/` | The Lucide twins, one file per concept, fill only |
| `svg-adjusted/` | The corrected outlines (plus, close, chat) and the moved chat twin |
| `tabler-svg/` | The three Tabler twins |

## Rules

- **Same grid and footprint.** A twin is drawn on Lucide's 24 grid, and its silhouette's outer edge is the outline's outer edge: the area inside a shape plus the 2 px stroke around it, with round caps and joins. Swapping outline and twin on selection moves nothing. Measured at 16 px, every twin's ink box is within 0.05 px of its outline's on every edge (`../measure/`).
- **Interior details become cuts.** A line inside a shape (the lines on a file, the hands of a clock, the fold of a page, a keyhole) is cut through the fill at a width of 2 on the 24 grid (1.33 px at 16 px), the same weight as Lucide's strokes, so it reads as the detail inverted.
- **Parts inside the fill are knocked out** with a gap of 1.5 (1 px at 16 px) around them, then drawn solid (the open folder's flap, the share arrow).
- **Lines that stand outside a shape stay strokes:** rays, sound waves, a lens handle, a microphone stand, a lid and handle.
- **Details that would clog are dropped:** the charge bars of a full battery.
- **Real geometry.** Every twin is one plain path with fill only, non-zero winding, no masks or strokes, so the framework can draw it as is. Curves come out as quadratic segments from Skia (a circle is eight of them; the error is well under 0.01 of the grid).

The judgement calls are written beside each construction in `twins.mjs` (the `note` fields) and listed on the comparison page.

## Lucide, adjusted

Three optical corrections, applied to the outline and its twin, everything else unchanged:

- **plus:** arms lengthened, so the plus spans 75% of the box instead of 66%.
- **close:** arms lengthened, so the cross spans 67% of the box instead of 59%.
- **chat:** the bubble moved up 0.75 on the grid (0.5 px at 16 px), because its tail made it sit low.

## Regenerating

Inside a Linux machine, in a folder of npm packages:

```sh
npm install canvaskit-wasm @iconify-json/lucide @iconify-json/tabler
node build.mjs <that folder> <output folder for the page's Iconify-form sets>
```

`build.mjs` reads Lucide's and Tabler's current drawings from the Iconify packages only to copy the outlines into the page's sets; the twins themselves come from the paths written in `twins.mjs` and `tabler.mjs`. When Lucide changes an icon, update its path there and rerun. The gap widths are `GAP` and `KNOCK` at the top of `twins.mjs`.

The twins were drawn against Lucide 1.92.0 and Tabler 3.58.0 (Iconify data of 2026-12-15).

## Licence

Lucide is licensed under the ISC licence, and the icons it derived from Feather under the MIT licence. Our twins and adjusted outlines are derivative drawings and are distributed under the same terms, with these notices:

```
ISC License

Copyright (c) 2026 Lucide Icons and Contributors

Permission to use, copy, modify, and/or distribute this software for any
purpose with or without fee is hereby granted, provided that the above
copyright notice and this permission notice appear in all copies.

THE SOFTWARE IS PROVIDED "AS IS" AND THE AUTHOR DISCLAIMS ALL WARRANTIES
WITH REGARD TO THIS SOFTWARE INCLUDING ALL IMPLIED WARRANTIES OF
MERCHANTABILITY AND FITNESS. IN NO EVENT SHALL THE AUTHOR BE LIABLE FOR
ANY SPECIAL, DIRECT, INDIRECT, OR CONSEQUENTIAL DAMAGES OR ANY DAMAGES
WHATSOEVER RESULTING FROM LOSS OF USE, DATA OR PROFITS, WHETHER IN AN
ACTION OF CONTRACT, NEGLIGENCE OR OTHER TORTIOUS ACTION, ARISING OUT OF
OR IN CONNECTION WITH THE USE OR PERFORMANCE OF THIS SOFTWARE.
```

Icons derived from Feather (among those here: calendar, clock, lock, moon, search, share, and the plus, cross and other strokes): MIT License, Copyright (c) 2013-present Cole Bemis. The full text is in Lucide's [LICENSE](https://github.com/lucide-icons/lucide/blob/main/LICENSE).

The three Tabler twins derive from Tabler Icons: MIT License, Copyright (c) 2020-2024 Paweł Kuna ([LICENSE](https://github.com/tabler/tabler-icons/blob/main/LICENSE)).
