---
id: T2386
title: Rows and tiles: an icon can be a drawing in colors
status: in-progress
owner: t2386-drawn-icons
area: kit
created: 2026-12-28
updated: 2026-12-28T14:24Z
parent: T775
---

## Goal

Files shows the new folders, and after them the icons for kinds of file, in its list, its columns and its grid.

Today a row of Table, a row of List and a tile of IconGrid take a sign in one color, or a picture whose corners are rounded and which has a hairline around it, as a thumbnail has. The new folders (T1907) and the kinds of file (T1128) are neither: they are drawings in several colors, with their own outline.

The owner chose the folders on 2026-12-28 and wants them in the dock and in Files.

## Done when

- [ ] A row of Table, a row of List and a tile of IconGrid draw an icon in colors, such as a folder or a kind of file, at 16, 64 and 96 points, with no corner and no hairline of a thumbnail
- [ ] On a selected row the icon has the look that its drawing names for it, and a thumbnail or an app's picture is as before
- [ ] A long list scrolls as smoothly as with today's icons, measured on both, and a check goes red with the change taken out

## Log

- 2026-12-28T13:24Z assigned: t2386-drawn-icons
- 2026-12-28T13:25Z started
- 2026-12-28T13:29Z Read how a row gets its icon and its picture today, and how the new folders are drawn (T1907).
  - a row's record holds an icon in one ink by a shared number, or decoded pixels by theirs. A file's bytes cannot stand in it: they are decoded after the row is drawn, and a row is whole in its first frame
  - the folders are an SVG with gradients, masks and soft shadows, written in the accent. So something has to make their pixels before the rows are drawn
  - a trial on a hosted runner measures how long that takes for the four folders at each size
  - the form in which a drawing is handed over is with t224-icons: one object a kind, asked for its SVG by size, accent and whether it lies on the accent
- 2026-12-28T13:34Z The trial ran on a hosted arm64 runner (gh-52305093969, 64 drawings, 0 failed): making one folder's pixels takes 0.4 ms for a list's 16 points at scale 2, 4.3 ms for 64 points and 9.3 ms for the grid's 96.
  - 15 kinds in a list cost about 6 ms, once. In the grid at 96 they cost about 140 ms, once, if all are in the first screen.
  - The page on the interface went to kit-coordinator and apps-coordinator (message 15787): `icon` takes a drawing where it takes a sign, with no new prop. Nothing is built yet.
- 2026-12-28T13:34Z blocked: Waits for kit-coordinator's yes to the page on the interface (message 15787) before anything is built
- 2026-12-28T13:35Z started
- 2026-12-28T13:35Z unblocked
- 2026-12-28T13:35Z kit-coordinator said yes to the interface as written; building starts.
  - In addition: measure the opening of a folder in the grid with six kinds in sight against signs; if the first frame comes more than 16 ms later, the pictures are made over the next frames, the place empty until then.
  - A change of accent, scale or size lets the old pictures go, with a check. The native function names itself as for our own drawings and refuses a long text.
- 2026-12-28T13:57Z Built on the branch: rows of Table and List and tiles of IconGrid take a drawing in colors, from one hook that FolderIcon uses too.
  - The file icons (T1128) are merged in, so a row can show all of them.
  - Plain tests: a new file of 8, and one for a condition inside another in a row's template. Each was seen red with its fault put back.
  - One of them found a real leak: a control held the pictures of its first size for as long as it stayed. Repaired.
  - Hosted job gh-52309745128 runs now: the native module's tests, the behavior part at the scales 1, 1.5 and 2 with 7 faults, and the scroll and the opening of a grid measured.
- 2026-12-28T14:11Z First hosted job (gh-52309745128): the module builds, 120 of its tests pass and clippy is clean. The size limit's test is red with the limit widened.
  - In table and list at the scales 1 and 2 each icon is the same picture as the renderer's own, to one level of 255.
  - Seven lines of the new part were red, by faults of the check and not of the icons. It cropped a tile that begins between two pixels a pixel too wide, and took an element that is not shown for one that is.
  - The bench missed the frames after the first. All three are corrected, and a second job runs with the seven faults and the measurements.
- 2026-12-28T14:24Z Second hosted job (gh-52312231482): the part drawn-icons passes, 22 lines at the scales 1, 1.5 and 2, and passes again after the faults. Each of the 7 faults was caught, in the lines expected.
  - Opening a folder of six kinds in the grid at 96 pt, where nothing was drawn yet, 12 times each, from the press to the frame with the first tiles:
  - at scale 2: signs 26 ms; drawings all at once 67 ms, 40 later, so over the 16 that were set; in turns 40 ms, 14 later, with every icon there at 73 ms.
  - at scale 1: signs 25 ms; all at once 36 ms; in turns 35 ms, with every icon there at 51 ms.
  - So the pictures stay in turns.
  - The figures of the scroll are not valid: the bench named the tables wrong and nothing moved. It now fails when a list does not glide.
  - The branch is merged with the 62nd build. A third job runs on that: the part, the parts of lists, tables and the grid beside it, and the scroll.
