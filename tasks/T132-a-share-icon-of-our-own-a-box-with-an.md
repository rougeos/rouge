---
id: T132
title: A share icon of our own: a box with an arrow, on the folder's lines
status: done
owner: icons agent
area: kit
created: 2026-12-18
updated: 2026-12-18T03:39Z
---

## Goal

The owner, 2026-12-18, after the coordinator explained why Lucide's share sits oddly in the Files toolbar (it runs from 2 to 22 on the 24 grid where the folder runs from 3 to 20, so its bottom line hangs lower and it stands taller):

"For the share icon, I think I don't love the lucide look in general. Can you make a new one in the lucide style, more aligned with other icons, and with the SF Symbols idea for share? (closed box with arrow)."

A new drawing in Lucide's construction (24 grid, 2 unit stroke, round caps and joins): a box with an arrow rising out of it, its bottom line and its top on the folder's, as an override of the outline with a filled twin that matches it.

The coordinator drew four candidates; the lead becomes the icon and the others are shown beside it in the canvas for the owner to compare.

## Done when

- [x] The share icon is our drawing, outline and filled twin, generated into the icon package; its bottom line and top are level with the folder icons'
- [x] A canvas entry shows the old icon, the new one and the alternates at toolbar sizes beside the folder icons
- [x] The workflow run read by the coordinator; landed on main; looked at in a picture from the Mac's renderer

## Log

- 2026-12-18T02:11Z started
- 2026-12-18T02:14Z Rendered candidate A and three variants (shaft to 14, narrower box) beside folder-plus and download at 14-20 px, scale 1 and 2, light and dark, with CanvasKit in a Linux build machine.
  - Chose A with the shaft shortened to y 14: the filled twin keeps 4 units of fill under the slot instead of 3, and the arrow sits 4 units into the box.
- 2026-12-18T02:17Z Pushed kit/t132 (f4e48b3):
  - overrides/share.svg (our outline),
  - overrides/share.filled.svg constructed in twins.mjs 'own' and written by build.mjs,
  - generator rerun (index.ts: 1 line, manifest: the share entry),
  - icons test measures share against folder (passes in a Linux build machine),
  - canvas entry ShareIcon.canvas.tsx.
- 2026-12-18T02:18Z Pictures of main (before) downloaded from main's newest workflow run; waiting on the branch's workflow run for the after pictures and the new canvas entry's pictures.
- 2026-12-18T02:42Z Workflow run 50208169236 on f4e48b3 passed: 16 of 16 jobs green (arm64 and x86_64 build, unit, pictures, conformance, behaviour 1-3; behaviour check; macOS).
  - Pictures from that run (the new canvas entry light and dark at scale 1 and 2, the Files toolbar before (main) and after) are in the main checkout's build/t132/pictures.
  - The new share sits on the folder's lines; it reads a little smaller and lighter than folder-plus (18 units wide in ink against the folder's 22). Work finished, ready for the coordinator's review.
- 2026-12-18T02:42Z checked: The share icon is our drawing, outline and filled twin, generated into the icon package; its bottom line and top are level with the folder icons'
- 2026-12-18T02:42Z checked: A canvas entry shows the old icon, the new one and the alternates at toolbar sizes beside the folder icons
- 2026-12-18T02:44Z Landed on main (5376c41) on run 50208169236, read by the coordinator (16 of 16 jobs passed): the share icon is our own drawing (a box open at the top with an arrow rising out of it, on the folder's lines 3 to 20), outline and filled twin as overrides.
  - The owner's canvas restarted to list the new entry (136 entries, 30 files, healthy) and the entry Foundations / Share icon rendered from main on the Mac's renderer and looked at, light and dark: ours is level with the folder at every size;
  - the closed-box alternate blots at 14 and 16 px as noted. Main's run on the landed tree is read before this is marked done.
- 2026-12-18T03:39Z checked: The workflow run read by the coordinator; landed on main; looked at in a picture from the Mac's renderer
- 2026-12-18T03:39Z done

## Result

On main since 5376c41: the share icon is our own drawing (a box open at the top, the arrow rising out of it), outline and filled, level with the folder icons at every toolbar size.

Main's run 50211631209 on that commit passed and was read by the coordinator; the canvas entry Foundations / Share icon was looked at from main on the Mac's renderer.

Other icons with the same misalignment are listed in the task's log, not redrawn.
