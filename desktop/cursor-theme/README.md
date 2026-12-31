# The cursor theme

Our cursor set (`kit/design/cursors/ours`) as an Xcursor theme named `rouge`: real bitmaps of the
vector cursors, for the programs that send their cursor as pixels instead of naming it (task T106,
decision D218). These are every X11 program and the older toolkits. Current GTK, Qt and SDL name
the cursor through cursor-shape and never read this theme on our desktop. Without it, such a
program falls back to its library's built-in picture: a 10 by 16 pixel two-colour arrow, half size
on a 2x display.

- `rouge/index.theme` and `rouge/cursors/`: the theme as the image installs it, under
  `/usr/share/icons/rouge`. Each of our 23 cursors is a file named after it (its CSS name). The
  older X11 names and the CSS names that have no drawing of their own are links to the file
  of the cursor that stands for them (the same table as `desktop/compositor/docs/cursors.md`).
- Sizes 24, 36, 48 and 72 pixels: a 24-point cursor at 1x, 1.5x, 2x and 3x. A drawing's picture
  is its box in points times the size over 24 (28x40 points for `progress`, so 84x120 pixels at
  72). The hot spot is the drawing's, rounded to whole pixels.
- `progress` and `wait` turn: 16 frames a turn of 960 ms, 60 ms each.
- The accent is the set's default (`#f0b100`). No shadow: the cursors drawn on our desktop have
  none either.
- `manifest.json`: what the theme was made from and what it holds (each source's hash, the sizes,
  the hot spots, the frames, each file's hash).

## Making it

`node desktop/cursor-theme/theme.mjs` renders the theme with resvg, at the version
`kit/design/cursors/tools/package.json` pins, installed under `build/cursors/tools` with `tools/yarn install`.
It runs on Linux in a build machine, never on the owner's Mac. The files it writes are committed.
The image installs them as they are, so the image does not depend on a rasterizer's rounding.

A change to a drawing in `kit/design/cursors/ours` means rendering the theme again and committing
it in the same change. `node desktop/cursor-theme/theme.mjs --check` fails when that was not done:
it renders nothing, so it cannot flake. It compares the sources' hashes and the committed files
with the manifest. The workflow `desktop` runs it on each push that touches the set, the theme or
the tool.
