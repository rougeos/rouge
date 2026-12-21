---
id: T139
title: Share icon: a taller box, the arrow may pass the folder's top
status: done
owner: icons agent
area: kit
created: 2026-12-18
updated: 2026-12-18T05:43Z
parent: T132
---

## Goal

The owner, 2026-12-18, on our share icon in the canvas: "For the share icon: better. The box can be a little taller, it's okay if the arrow ends a little higher than the folder. It's the when the main box shape is off that it looks bad."

So the rule for an icon made of a box and something rising out of it:
- the box is what must sit right beside its neighbours (its bottom on their line, its height and weight close to theirs);
- the arrow may pass their top line.

## Done when

- [x] The share icon's box is taller, its bottom still on the folder's line; the arrow may end above the folder's top; outline and filled twin, generated into the package
- [x] The canvas entry shows the new one as shipped beside the previous one and one or two alternates at toolbar sizes;
  - the test's rule follows the owner's (the box, not the arrow, is held to the neighbours' lines)
- [x] The rule written in the icons' notes, with the list of other icons it would apply to
- [x] The workflow run read by the coordinator; landed on main; looked at in a picture from the Mac's renderer

## Log

- 2026-12-18T04:42Z started
- 2026-12-18T04:46Z Rendered six candidates (first drawing; top 9 and 8, 16 wide; top 9 with the shaft to 13; top 9 and 8, 18 wide) beside folder-plus and search at 14-20 px, scale 1 and 2, light and dark.
  - Chose the box 3 to 21 by 8 to 20, arrow 2 to 13: closest to the folder body's weight, and at 16 px its top edge lands on one row (row 5 at 92%; top 9 splits 58/58 over rows 5 and 6; top 10 was 92% row 6).
  - Pushed kit/t139 at 5f837da: outline, twin (own construction; every other twin byte-identical), package regenerated (index.ts 1 line, manifest unchanged), test on the owner's rule (6/6 pass), canvas entry, rule and icon list in lucide-filled/README.md.
  - Typecheck passed on the remote machine; waiting for the workflow run.
- 2026-12-18T05:02Z Workflow run 50226939829 on 5f837da: arm64 verdict passed (build, unit, pictures, conformance, behaviour 1-3, behaviour check, macOS all green; x86_64 jobs green except conformance still running when read).
  - Pictures in the main checkout's build/t139: the canvas entry light and dark at scale 1 and 2, the Files window after, and the magnified candidate sheets. Finished; ready for the coordinator's review.
- 2026-12-18T05:05Z Reviewed by the coordinator: run 50226939829 on kit/t139, all 16 jobs passed; the entry's pictures looked at. Landed on main as b89993cc (one commit; the files are the tested ones).
  - The owner's canvas reloaded it (141 entries, none failed) and the entry rendered from main on the Mac's renderer was looked at: the box 18 by 12 on the folder's line, the arrow a unit above the folder.
  - One cosmetic fault left in the entry: its guide lines come out red, gray or yellow depending on the size, because they sit at fractional positions. Done is marked on main's own run.
- 2026-12-18T05:05Z checked: The share icon's box is taller, its bottom still on the folder's line; the arrow may end above the folder's top; outline and filled twin, generated into the package
- 2026-12-18T05:05Z checked: The canvas entry shows the new one as shipped beside the previous one and one or two alternates at toolbar sizes;
  - the test's rule follows the owner's (the box, not the arrow, is held to the neighbours' lines)
- 2026-12-18T05:05Z checked: The rule written in the icons' notes, with the list of other icons it would apply to
- 2026-12-18T05:43Z checked: The workflow run read by the coordinator; landed on main; looked at in a picture from the Mac's renderer
- 2026-12-18T05:43Z done

## Result

The share icon with a taller box is on main (b89993cc); main's run 50229435476 on that commit passed in full, read by the coordinator; the entry rendered from main with the Mac's renderer and looked at.

Left with the owner: whether the other icons the box rule would apply to (upload, download, import, external link, the drive arrows) are redrawn.
