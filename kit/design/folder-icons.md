# Folder icons

What a folder looks like, wherever one is shown: the dock, Files, a dialog (T1907). One component of the library draws it, `FolderIcon`; a row of a table or a list and a tile of a grid show the same drawing by `drawnIcons`.

The owner asked for it on 2026-12-27: "work on a folder icon to use in dock and in Files app (with special versions for documents, downloads, projects)". The look was settled over three rounds, on 2026-12-28:

- "Front tab design works."
- "Not sure I love the blue. Let's try with the accent."
- "The specialized icons are childish, we need something more mature." Then, of the signs as they are: "Ok for the pressed in look."
- "Height might be too low vs app icons."
- Of the bar: "Download: under the arrow."

## The drawing

- **The front carries the tab.** Behind it, to the end of the tab, a sheet of white paper shows, and behind that the folder's back.
- **The material is that of the [app icons](app-icons.md):** faces lit from above, a side below the front, a soft shadow.
- **It is as wide as an app's tile and 14 of its 16 rows high.** That is 87 to 89% of an app icon's height at every size, and 88% of its area. At 12 rows (75%) it looked low beside them; at 15 it looks like a box.
- **Every straight edge is on a sixteenth of the tile:** whole pixels at 16, 48, 64 and 96, and every second line at 40. The picture is 1.25 times the tile, and so a whole number of pixels too; the rest of it is room for the shadow.

It is drawn in code (`packages/components/src/folder-drawing.ts`), not kept as a file, since its colors follow the accent.

## The color

The folder is in the accent. Every tone is made from it by one rule (`folder-colors.ts`), in OKLCH: the accent's hue, with a fixed step of lightness for each face. A warm accent turns toward yellow where it is lit and toward orange in its shade, because a yellow that is only darkened goes green and brown.

- **In dark the folder keeps the light accent.** The theme's dark accent, darkened again for the side and the shade, made a brown folder.
- **On a row that is selected, in the accent, the folder is pale,** pale all over, the front the palest, and without a shadow: in its own color it would vanish there, and a deep tone or a shade beside a pale front reads as a shadow that does not belong. In a grid, where a selected item has a gray shape behind it, the folder stays as it is.
- The rule was tried on eight other hues. Which accents a person is offered is not settled (T1530).

## The signs

Documents, Downloads and Projects have a sign: lines of text, an arrow down, angle brackets. A folder that is none of them has none.

- **One stroke, a sixteenth of the tile wide,** in the middle of the front.
- **Pressed into the front,** in a deeper tone of the folder's own color: at least 1.6:1 against it, and 2:1 at 16. No second color, and no little pictures.
- **At 16 the signs are redrawn on whole pixels,** a tone deeper and without the shaded wall, which would only gray them.

A new sign follows the same four rules, and is told from the others at 16 before it is shown to anybody.

## A download's bar

While something is downloaded to a folder, a groove in its front fills with white. It is a sixteenth high, and as far from the folder's foot as from its sides. The sign moves up to make room.

## Using it

`<FolderIcon kind="downloads" size={…} progress={0.62} />`. `size` means what it means for `AppIcon`: the side of the box, of which the folder is 832 of 1024. A tile of 48 points has a `size` of 48 × 1024 / 832, centered on it. The tile has to be on whole points, or the edges are soft.

In a table, a list or a grid it is the row's or the item's icon: `icon: file => (file.isFolder ? drawnIcons.folder : drawnIcons.pdf)`. The row draws it at its own size, and the pale one where it is selected in the accent.
