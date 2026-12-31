# File icons

What a file looks like where Files shows it: in a list, in a grid, in a dialog (T1128). They stand beside the [folder](folder-icons.md), which has the same grid, light and signs. A row or a tile shows one by `drawnIcons`.

The owner asked for them on 2026-12-28, of the folder's round: "Let's try also building an icon set for file types, because now it's jaring next to the lucide outlines."

**The color of the signs** is a hue for each kind, all of one lightness; text and any other file are gray. The owner chose it on 2026-12-31: "Color for each kind looks good. I would try that and then depending on how it feels to use I'll tweak further." The hues are `SIGN_COLORS` in `packages/components/src/file-drawing.ts`.

## The drawing

- **A sheet of white paper with its upper right corner folded.** It is as high as an app's tile, and 12 of its 16 columns wide.
- **One paper for light, dark and a selected row.** Its edge is a shade and not a color. On a row that is selected the paper stays white, and does not take the row's ink: that is our choice, and the owner may change it. On a row selected in the accent the sheet has no edge and no shadow, since a shade over an accent reads as a dark outline.
- **Every straight edge is on a sixteenth of the tile,** and the picture is 1.25 times the tile, both as the folder's.

## The signs

| Kind | Sign |
| --- | --- |
| `text` | Four lines, the last one short |
| `pdf` | The three letters; at 16, where they do not fit, a band across the sheet |
| `image` | Two hills and a sun |
| `video` | A triangle, as on a play button |
| `audio` | Two notes, joined |
| `sheet` | A table with a head and a first column |
| `slides` | A screen on its stand |
| `code` | Angle brackets, as on Projects |
| `archive` | A zip from the upper edge, with its pull |
| `file` | None: any file that is of no other kind |

- **Pressed into the paper,** as the folder's are into its front.
- **At 16 they are redrawn on the pixels,** in a deeper tone and without the wall.
- An app has an icon of its own, so it is not a kind here.

A new kind is told from all the others at 16, in gray, before it is shown to anybody. Today the two most alike are `archive` and `file`: 22 of their 256 pixels differ clearly.
