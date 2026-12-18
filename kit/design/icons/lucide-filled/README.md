# Filled twins for Lucide (and three for Tabler)

Lucide has no filled icons. This folder holds filled twins we drew for the 36 shape concepts of the icon comparison ([../README.md](../README.md)), a second batch of 56 for the shapes among the icons the reference app uses, a lightly corrected variant of three Lucide outlines, and three twins for Tabler icons that have none. They are **our own first drafts**, derived from Lucide's and Tabler's drawings; they are not part of either project.

Status: the source of the filled twins in `kit/packages/icons` (D68). The first 36 were drafts for the owner's choice of icon set (Q81); the second batch was drawn on 2026-12-15 after that choice.

| Path | What it holds |
| --- | --- |
| `twins.mjs` | The construction of each Lucide twin (the editable source; the second batch is keyed by Lucide name), the twins of our own outlines (`own`), and the "adjusted" corrections |
| `tabler.mjs` | The construction of the three Tabler twins (share-2, users, volume) |
| `build.mjs` | Builds every twin with Skia's path operations and writes plain filled SVG paths; the twins of our own outlines go next to them, as `../overrides/<name>.filled.svg` |
| `svg/` | The Lucide twins, one file per concept, fill only |
| `svg-adjusted/` | The corrected outlines (plus, close, chat) and the moved chat twin |
| `tabler-svg/` | The three Tabler twins |

## Rules

- **Same grid and footprint.** A twin is drawn on Lucide's 24 grid, and its silhouette's outer edge is the outline's outer edge: the area inside a shape plus the 2 px stroke around it, with round caps and joins. Swapping outline and twin on selection moves nothing. Measured at 16 px, the first 36 twins' ink boxes are within 0.2 px of their outlines' on every edge (`../measure/`). Lucide draws at a 2 px stroke; the framework's controls use 1.75, which makes the outline 0.08 px smaller on each side at 16 px than the twin.
- **Interior details become cuts.** A line inside a shape (the lines on a file, the hands of a clock, the fold of a page, a keyhole) is cut through the fill at a width of 2 on the 24 grid (1.33 px at 16 px), the same weight as Lucide's strokes, so it reads as the detail inverted.
- **Parts inside the fill are knocked out** with a gap of 1.5 (1 px at 16 px) around them, then drawn solid (the open folder's flap). Where the gap would be under a device pixel at 14 px, the part gets a wider slot instead (the share arrow, below).
- **Lines that stand outside a shape stay strokes:** rays, sound waves, a lens handle, a microphone stand, a lid and handle.
- **Details that would clog are dropped:** the charge bars of a full battery, the inner faces of the three stacked cubes.
- **Interior lines that run to the edge stop at a rim** (second batch): a cut ends 2 units inside the edge's centre line, so a rim as wide as a stroke keeps the silhouette whole (the box's faces, the briefcase's straps, the card's stripe). Lines that are the icon's point (a crosshair's ticks, a ruler's marks) are cut through the edge instead.
- **The frontmost of a stack is filled; those behind stay strokes,** kept clear of it by the knock gap (square-stack, layers). Copy is the exception: both its sheets are filled (below).
- **Framed icons are filled whole** with their dividers as cuts (the panel icons, app-window), so the twin weighs as much as the others; the side a panel is on still shows.
- **Real geometry.** Every twin is one plain path with fill only, non-zero winding, no masks or strokes, so the framework can draw it as is. Curves come out as quadratic segments from Skia (a circle is eight of them; the error is well under 0.01 of the grid).

The judgement calls are written beside each construction in `twins.mjs` (the `note` fields) and listed on the comparison page.

## The second batch: the icons the reference app uses

The reference app uses 102 Lucide icons (its imports from Lucide, read from its source on 2026-12-15, resolved to Lucide 1.92.0 names). 19 already had a twin from the first batch. Of the other 83, 56 are shapes and now have a twin; 27 have **no twin by design**, because they are pure strokes with nothing to fill, or, for the ellipsis, already solid dots:

arrow-down, arrow-down-to-line, arrow-left, arrow-right, arrow-up, audio-lines, chart-column, check, chevron-down, chevron-left, chevron-right, code-xml, download, ellipsis, external-link, list, loader-circle, log-out, minus, paperclip, plus, rotate-ccw, rotate-cw, sliders-horizontal, split, square-dashed, x.

Five weaker twins of the first batch were in the list. Four were redrawn: users (the person behind is a whole figure with the front one knocked out of it), panel-left (filled whole, with the divider as a cut), folder-open (a wider gap at the flap) and app-window (dividers at full gap width, stopped short of the top edge). copy now knocks the front sheet out of the back one, but its back sheet already ended clear of the front, so its drawing did not change. image, share and calendar are not among the reference app's icons and were left as they were. Copy, share and calendar were redrawn later (see "The three redrawn for small sizes").

Every pair is on the canvas, in the entry "Icon twins" (Foundations/Icons), at 14, 16, 20 and 24 px. Judged there at scale 2 in light and dark, of the 61 drawn or redrawn in this batch:

- **Need a designer (5):** folder-git-2 (the graph knocked out of the folder reads as a blob), earth (the coastline cuts break the disc into pieces), crosshair (a disc with notches loses the crosshair at 14 and 16 px), container (the ribs read as letters), square-mouse-pointer (the pointer shows only as the gap around it).
- **Acceptable (14):** boxes, rocket, pipette (the gap between bulb and tube closes up), square-pen, sticky-note-plus, globe, cookie (the chips are specks at 14 px), library-big, image-down, key-round (the dot is small), locate-fixed, folder-open, copy, app-window.
- **Good (42):** the rest.

The reference app's own drawings that replace Lucide's: the chat bubble raised 0.75, and a longer plus and cross, which we already override in the same way; a square inset to 14 units, used only filled as a stop button, which is a choice for that button rather than a fault of the square; a brand mark; and a folder with a corner plus, a new icon drawn 18 units tall to line up with the square icons beside it. That last one points at a real difference: Lucide's folders are 17 units tall (3 to 20), so they sit 0.33 px high at 16 px next to square icons. Correcting it means redrawing the whole folder family together; it is left as a proposal.

## Twins of our own outlines

Where we draw our own outline (`../overrides/<name>.svg`), its twin is constructed by the same rules in `twins.mjs` (`own`), from our drawing's geometry, and `build.mjs` writes it beside the outline as `../overrides/<name>.filled.svg`. The icon set's manifest then names both as overrides.

- **folder** (T179, 2026-12-18): after the reference app's taller folder. The owner found the share icon's box too rectangular and asked whether the folder was too squat; the reference app draws its folder with a plus one unit taller than Lucide's so that it lines up with the other title bar icons. Ours is Lucide's folder with its body one unit taller: the bottom line at 21 instead of 20 (center lines 2 to 22 wide, 3 to 21 tall), the tab unchanged. The twin fills it whole, as the twin of Lucide's folder does. Folder-plus takes the same body (below); the other folder-shaped icons (folder-open and the rest) are still Lucide's and end at 20, and the compare entry shows what the same unit would do to folder-open. At 16 px (scale 1) every horizontal line of the taller folder falls between two pixel rows (3, 6 and 21 on the grid land on 2.0, 4.0 and 14.0 px), so each is drawn at about 58% in two rows and looks slightly soft; the share's bottom line does the same, its box top (8) does not. Moving the drawing down half a unit would put all of them on a row at 16 px, but it would soften the tab and body top at 14 px and the bottom and tab at 20 px, so it is not done.
- **folder-plus** (T179, 2026-12-18): the new folder, on the taller folder's body, because the reference app's taller folder is itself a folder with a plus, and because Lucide's stood a unit short beside the folder and share in the Files toolbar. The plus is Lucide's, moved down half a unit (center 13.5, 10.5 to 16.5) to stay centered in the taller body; at 16 px its bar then splits between two rows like the folder's lines (at 13 it was crisp, but sat half a unit high). The twin fills the body whole and cuts the plus out, as the twin of Lucide's folder-plus does. In the Files toolbar (16 px) New Folder and Share now end on the same pixel row at scale 1 and 2, measured from the pictures.
- **share** (T132, T139 and T179, 2026-12-18): the owner asked for a share icon of our own in Lucide's construction, showing a box with an arrow rising out of it (Lucide's share runs from 2 to 22 on the grid). The first drawing (T132) put the whole icon on the folder's lines, with a box 16 by 10; the owner found the box too small (rule below). The second (T139): a box 18 by 12; the owner found it too rectangular. The drawing that ships (T179, candidate C of four): a box 14 wide and 13 tall (centre lines 5 to 19 and 8 to 21, corner radius 2), close to square, its bottom on the taller folder's bottom line, open at the top where the arrow leaves it (the top edge's two stubs end 2 units clear of the shaft), and an arrow from 2 down to 13 with a head 3 units wide each side. At 16 px and a 1.75 stroke the box's top edge lands on one pixel row (92% of row 5); its bottom at 21, like the taller folder's, splits over rows 13 and 14 at 58% each (at 20 it was 92% of row 13): the price of the taller folder at 16 px. The twin fills the box and stands the shaft in a slot 6 units wide, as the twin of Lucide's share does, so the gap each side of the shaft is 2 units and 6 units of fill stay under the slot. The twin of Lucide's share above stays for the comparison page; the icon set no longer ships it. The candidates are in the canvas entry "Icons: folder and share (compare)".

### The rule for a box with something rising out of it

The owner, 2026-12-18, on the first drawing of share: "For the share icon: better. The box can be a little taller, it's okay if the arrow ends a little higher than the folder. It's the when the main box shape is off that it looks bad."

So, for an icon made of a box (or tray) and a part that rises out of it or passes its edge: the **box** is what must sit right beside its neighbours: its bottom on the folder's bottom line (21 on the grid since T179; 20 before), its top near the folder body's top (6; the share's is at 8), its height and weight close to the folder body's. The **part** that rises (an arrow) may pass the folder's top line (3), up to the grid's edge. `packages/icons/test/icons.test.mjs` holds share to it: the box's ink bottom on the folder's within half a unit, its ink top from the folder body's ink top (5) to 3 units below it, the arrow only inside the grid.

Other icons of the set that miss the folder's lines (centre lines, top to bottom; Lucide's folder is 3 to 20, ours 3 to 21 since T179, so each of these is now a unit off the other way where it ends at 20, and level where it ends at 21), and whether this rule would apply (none redrawn):

| Icon | Lines | Under this rule? |
|---|---|---|
| upload | 3 to 21 | Yes: a tray (3 to 21 wide, 15 to 21) with an arrow rising out of it; the tray's bottom is a unit low and the tray is short (6). |
| download | 3 to 21 | Yes, the same tray with the arrow coming down into it; the tray's bottom a unit low. |
| import | 3 to 19 | Yes: a box (5 to 19) with an arrow entering through its open top; the box's bottom a unit high. |
| external-link | 3 to 21 | Yes: a box (6 to 21) with an arrow leaving past its top right corner; the box's bottom a unit low. |
| hard-drive-upload, hard-drive-download | 2 to 22 | Yes: a drive (14 to 22) with an arrow above it; the drive's bottom two units low, and it is short (8). |
| log-out, log-in | 3 to 21 | No: the bracket is the box and nothing rises above it; the arrow goes sideways. Held whole, the bracket's bottom is a unit low. |
| archive | 3 to 21 | No: a box with a lid and nothing rising; held whole, a unit low. |
| file-up, file-down | 2 to 22 | No: the arrow is inside the page; a page icon like every file icon (2 to 22). |
| share-2 | 2 to 22 | No: three nodes joined by lines, no box. |

## Lucide, adjusted

Three optical corrections, applied to the outline and its twin, everything else unchanged:

- **plus:** arms lengthened, so the plus spans 75% of the box instead of 66%.
- **close:** arms lengthened, so the cross spans 67% of the box instead of 59%.
- **chat:** the bubble moved up 0.75 on the grid (0.5 px at 16 px), because its tail made it sit low.

## The three redrawn for small sizes

Copy, share and calendar were judged the weakest twins at 14 px and scale 1, and redrawn on 2026-12-16; the owner chose all three redraws over the first versions (D68, refinement of 2026-12-16), and the redraws are what ships. The first versions are in the history of `twins.mjs`.

- **share:** the arrow stands in a slot 6 units wide cut into the tray, so the gap each side of the shaft is 2 units (1.17 px at 14 px); the first version knocked the arrow out with the 1.5 gap (0.88 px, a grey smear at scale 1).
- **calendar:** the box starts at 4 instead of 2 (18 tall, 20 wide), so the rings stand 3 units clear above it (1.75 px at 14 px); the first version merged them into the header, where they showed as 1-unit bumps (0.58 px, invisible at scale 1). The header gap stays 2 units.
- **copy:** the sheet behind is filled too, as an L around the front sheet with the 1.5 knock gap; the first version kept it as a 2-unit stroke (1.17 px at 14 px), which scale 1 draws grey.

They are on the canvas at the top of "Icon twins" (Foundations/Icons), in a toolbar beside folder and star.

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
