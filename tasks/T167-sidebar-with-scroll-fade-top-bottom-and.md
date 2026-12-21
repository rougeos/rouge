---
id: T167
title: Sidebar with scroll fade: top, bottom and scroll bar on the content panel's edges
status: done
owner: scroll fade agent
area: kit
created: 2026-12-18
updated: 2026-12-18T08:16Z
---

## Goal

The owner, 2026-12-18, after trying the scroll fade in the canvas: "Two small changes to the sidebar with scrollfade: - Align the top with the black panel to the right. - Align the bottom with the black panel to the right. - That also means aligning the scrollbar start/end."

(The black panel is the window's content panel, as it looks in dark.)

## Done when

- [x] Measured first, from the renderer's boxes: where the faded sidebar's scroll area and its scroll bar start and end today, against the top and bottom edges of the content panel beside it
- [x] In a sidebar with the scroll fade, the scroll area's top edge is on the line of the content panel's top edge and its bottom edge on the line of the panel's bottom edge, so the fades end exactly there;
  - the scroll bar's track starts and ends on the same two lines
- [x] A sidebar without the scroll fade is unchanged, and nothing else about the fade changes; a check holds the four edges, in light and dark; the three entries updated
- [x] The workflow run read by the coordinator; landed on main; looked at from the Mac's GPU renderer

## Log

- 2026-12-18T07:14Z started
- 2026-12-18T07:29Z Measured (compare entry, scale 1, window-relative pt, window 400 tall): content panel 38 to 392.
  - Faded sidebar today: scroll area 42 to 400 (the window's edge), thumb 47 at the top and 396 at the end, first row 70. The 4 pt at the top is the pane's pt-1;
  - the bottom runs 8 pt past the panel (the card's mb-2).
- 2026-12-18T07:29Z Change: the faded Sidebar's list takes the 4 pt as a content inset (pt 4) and, in the unified layout, stops the toolbar inset above the pane (mb 8); a pane holding a faded sidebar has no top padding.
  - After: scroll area 38 to 392 on the panel's lines, thumb 42.5 to 387.5 (the bar's own 4.5 inside), first row still 70, strip below the panel empty; the sidebar without the fade unchanged (42 to 400).
  - New checks fade.edges.* (list, bar, below, first-row, without) in light and dark pass at scale 1 and 2 with the rest of fade.py; tsc clean. Pushed; pictures under build/t167/.
- 2026-12-18T07:45Z Run 50248573647 on 41981306: every arm64 job passed; fade.edges.* ran in shard 1 on the runner. Ready for the coordinator.
- 2026-12-18T07:45Z Landed on main as 65c318c1 (signed) on run 50248573647, read by the coordinator (every arm64 job and macOS green). TSX only: the owner's canvas reloaded it, healthy.
  - The middle entry rendered on the Mac's GPU renderer and looked at magnified in dark: the list is clipped on the line of the content panel's top edge and ends on the line of its bottom edge;
  - the strip below the panel is empty.
  - The scroll bar's thumb is not visible in a still picture; its ends are held by the check (42.5 to 387.5 against the panel's 38 to 392: the bar's usual 4.5 pt gap inside the lines).
- 2026-12-18T07:45Z checked: Measured first, from the renderer's boxes: where the faded sidebar's scroll area and its scroll bar start and end today, against the top and bottom edges of the content panel beside it
- 2026-12-18T07:45Z checked: In a sidebar with the scroll fade, the scroll area's top edge is on the line of the content panel's top edge and its bottom edge on the line of the panel's bottom edge, so the fades end exactly there;
  - the scroll bar's track starts and ends on the same two lines
- 2026-12-18T07:45Z checked: A sidebar without the scroll fade is unchanged, and nothing else about the fade changes; a check holds the four edges, in light and dark; the three entries updated
- 2026-12-18T08:16Z checked: Measured first, from the renderer's boxes: where the faded sidebar's scroll area and its scroll bar start and end today, against the top and bottom edges of the content panel beside it
- 2026-12-18T08:16Z checked: In a sidebar with the scroll fade, the scroll area's top edge is on the line of the content panel's top edge and its bottom edge on the line of the panel's bottom edge, so the fades end exactly there;
  - the scroll bar's track starts and ends on the same two lines
- 2026-12-18T08:16Z checked: A sidebar without the scroll fade is unchanged, and nothing else about the fade changes; a check holds the four edges, in light and dark; the three entries updated
- 2026-12-18T08:16Z checked: The workflow run read by the coordinator; landed on main; looked at from the Mac's GPU renderer
- 2026-12-18T08:16Z done

## Result

On main (65c318c1). A faded sidebar's list starts and ends on the content panel's edges, and the scroll bar's track runs between them.

Main's run 50251534595 on b9b31acd passed (arm64 and macOS; the x86_64 build too; x86_64 tests did not run there, see T152). Looked at magnified on the Mac's GPU renderer in dark, both ends.

Open for the owner: whether sidebars without the fade should follow.
