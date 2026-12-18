---
id: T139
title: Share icon: a taller box, the arrow may pass the folder's top
status: in-progress
owner: icons agent
area: kit
created: 2026-12-18
updated: 2026-12-18T05:02Z
parent: T132
---

## Goal

The owner, 2026-12-18, on our share icon in the canvas: "For the share icon: better. The box can be a little taller, it's okay if the arrow ends a little higher than the folder. It's the when the main box shape is off that it looks bad." So the rule for an icon made of a box and something rising out of it: the box is what must sit right beside its neighbours (its bottom on their line, its height and weight close to theirs); the arrow may pass their top line.

## Done when

- [ ] The share icon's box is taller, its bottom still on the folder's line; the arrow may end above the folder's top; outline and filled twin, generated into the package
- [ ] The canvas entry shows the new one as shipped beside the previous one and one or two alternates at toolbar sizes; the test's rule follows the owner's (the box, not the arrow, is held to the neighbours' lines)
- [ ] The rule written in the icons' notes, with the list of other icons it would apply to
- [ ] The workflow run read by the coordinator; landed on main; looked at in a picture from the Mac's renderer

## Log

- 2026-12-18T04:42Z started
- 2026-12-18T04:46Z Rendered six candidates (first drawing; top 9 and 8, 16 wide; top 9 with the shaft to 13; top 9 and 8, 18 wide) beside folder-plus and search at 14-20 px, scale 1 and 2, light and dark. Chose the box 3 to 21 by 8 to 20, arrow 2 to 13: closest to the folder body's weight, and at 16 px its top edge lands on one row (row 5 at 92%; top 9 splits 58/58 over rows 5 and 6; top 10 was 92% row 6). Pushed kit/t139 at 5f837da: outline, twin (own construction; every other twin byte-identical), package regenerated (index.ts 1 line, manifest unchanged), test on the owner's rule (6/6 pass), canvas entry, rule and icon list in lucide-filled/README.md. Typecheck passed on the remote machine; waiting for the workflow run.
- 2026-12-18T05:02Z Workflow run 50226939829 on 5f837da: arm64 verdict passed (build, unit, pictures, conformance, behaviour 1-3, behaviour check, macOS all green; x86_64 jobs green except conformance still running when read). Pictures in the main checkout's build/t139: the canvas entry light and dark at scale 1 and 2, the Files window after, and the magnified candidate sheets. Finished; ready for the coordinator's review.
