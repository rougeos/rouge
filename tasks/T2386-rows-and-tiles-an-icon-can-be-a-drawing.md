---
id: T2386
title: Rows and tiles: an icon can be a drawing in colors
status: done
owner: t2386-drawn-icons
area: kit
created: 2026-12-28
updated: 2026-12-28T16:00Z
parent: T775
---

## Goal

Files shows the new folders, and after them the icons for kinds of file, in its list, its columns and its grid.

Today a row of Table, a row of List and a tile of IconGrid take a sign in one color, or a picture whose corners are rounded and which has a hairline around it, as a thumbnail has. The new folders (T1907) and the kinds of file (T1128) are neither: they are drawings in several colors, with their own outline.

The owner chose the folders on 2026-12-28 and wants them in the dock and in Files.

## Done when

- [x] A row of Table, a row of List and a tile of IconGrid draw an icon in colors, such as a folder or a kind of file, at 16, 64 and 96 points, with no corner and no hairline of a thumbnail
- [x] On a selected row the icon has the look that its drawing names for it, and a thumbnail or an app's picture is as before
- [x] A long list scrolls as smoothly as with today's icons, measured on both, and a check goes red with the change taken out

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
- 2026-12-28T14:45Z Third hosted job (gh-52314716454), on the 62nd build: green.
  - The part drawn-icons passes, 22 of 22, and an eighth fault (a thumbnail that is lost) was caught. Ten parts beside it pass, 526 lines: the icon grid, tables and their rows, lists, the sidebar's rows, a name edited in its row, the first rows, Files' home, the row templates.
  - A scroll through 10,000 rows, signs and drawings in turn on the same runner, 12 rounds each:
  - at scale 1: 1104 frames for both; 1.72 ms of processor a frame with signs, 1.66 with drawings.
  - at scale 2: 1104 frames for both; 2.67 ms with signs, 2.73 with drawings.
  - The branch's head is 868190736, on the ground of the 63rd build. A test of a name edited in a row with a drawing came after that job; it is a plain one and passes.
- 2026-12-28T14:50Z Joined to the 63rd build. Two repairs after it, both on the branch: the check's test app broke the component structure's test (847dda2e6), and the new canvas page Drawn Icons / Rows and tiles was cut off at its foot (ad6a6e91b).
  - All 253 plain tests of the components' package pass on that ground.
  - Looked at the canvas pages of drawn icons, folders and the grid, drawn off screen in light and dark: right in rows and tiles, but for that foot. Its new picture is being drawn (gh-52319213928).
  - Left to the 63rd's own run: x86_64, macOS, and the part drawn-icons once more. Nothing was measured on a GPU.
- 2026-12-28T14:50Z checked: A row of Table, a row of List and a tile of IconGrid draw an icon in colors, such as a folder or a kind of file, at 16, 64 and 96 points, with no corner and no hairline of a thumbnail
- 2026-12-28T14:50Z checked: On a selected row the icon has the look that its drawing names for it, and a thumbnail or an app's picture is as before
- 2026-12-28T14:50Z checked: A long list scrolls as smoothly as with today's icons, measured on both, and a check goes red with the change taken out
- 2026-12-28T14:50Z Kit coordinator: in the 63rd joint build (868190736, 847dda2e6, ad6a6e91b).
- 2026-12-28T14:55Z The canvas page "Rows and tiles", drawn again from ad6a6e91b (hosted job gh-52319213928, passed) and looked at in light and dark: whole to its foot, pale folder on the accent row, colors on the gray one.
  - Both last commits are in the 63rd build. What is left is that build's own run and its landing.
- 2026-12-28T15:01Z A fault in the 63rd's early whole run (52318696670, conformance-frames): first-frame.entries, the page Components/Folder Icon/Sizes and states. 1 of 5 samples has places still empty at its fourth frame, since FolderIcon's large pictures come in turns too.
  - Repair: what a window's first frame asks for is drawn before that frame; only what comes later goes in turns.
- 2026-12-28T15:09Z Repaired on kit/t2386-drawn-icons, on the 63rd's ground: 29b104964 (a control draws all it asks for before its frame, no turns; the last two sizes that nothing shows stay) and 3b0a3ec24 (the check of a table's heading, row-icon-ink.mjs, sees a drawn icon in the snapshot: red when a name starts elsewhere, or 24 pt further with nothing drawn before it).
  - Plain tests: components 256 of 256. Two hosted jobs run: gh-52322466143 (first frame five times, and red with the turns; the part; the cost) and gh-52322489163 (the snapshots with all their checks).
- 2026-12-28T15:10Z Kit coordinator asked: does a person pass through many sizes in a row, each of which would hold a frame up for its drawings? Not today. IconGrid takes 48, 64 or 96 points and Files shows 96 alone, with no slider and no zoom; rows are always 16. FolderIcon takes any size, and nothing on the 63rd's ground moves one.
  - If a slider comes: while the hand moves, the grid shows the pictures of the nearest size that it has, stretched to the tile (a picture is given its box already), and draws the right size once, when the hand rests.
- 2026-12-28T15:22Z gh-52322489163 (29b104964, Linux arm64): the whole snapshots.sh is green at both scales, 1363 PASS and 0 FAIL. The eight lines of table-heading.table that stood red now read 'with icons', and the tables without icons still read 'without'.
- 2026-12-28T15:31Z gh-52322466143 (29b104964, Linux arm64): Folder Icon's page is whole in its first frame, 5 runs of 5; drawn-icons 22 of 22; seven parts beside it 435 of 435. The page Drawn Icons / Rows and tiles was red 5 of 5.
  - Cause, read from the code: its icon grids are empty for one frame until they know their width (T2395), which the grid's own pages declare and this one did not. 6971377a0 declares its two grids; a job with six runs of it is to prove that.
  - The cost of a first opening is not measured by the bench any more, since the pictures stay from one opening to the next (31 and 31 ms at scale 1, signs and drawings; 32 and 34 at scale 2). So the table is out of images.md. All at once with nothing drawn yet was measured before the repair, six openings: 36 ms at scale 1 and 67 at scale 2, signs 25 and 26.
- 2026-12-28T15:40Z gh-52326919439 (6971377a0, Linux arm64): Drawn Icons / Rows and tiles is green 6 runs of 6 with its grids declared. The page beside it, Kinds of file, was red 6 of 6: its pictures show labels and holes, since it gave its SVGs as bytes, which are decoded beside the frame.
  - 7b1346a1e draws that page through useDrawnIcons, as rows and tiles do. gh-52328288159 runs all these pages six times on it.
- 2026-12-28T15:44Z gh-52328288159 (7b1346a1e, Linux arm64): first-frame.entries green 6 runs of 6, 11 entries each: both pages of Drawn Icons, Folder Icon, Icon Grid and Buttons.
  - Not run on 7b1346a1e itself: snapshots.sh and the part drawn-icons, which were green on 29b104964. What came after changes two canvas entries' settings and source, a plain test and text.
- 2026-12-28T15:59Z Kit coordinator: on main with the 63rd build (0076a2596). Whole runs of kit and of the compositor green on arm64 but for one known line of a check (T2396); x86_64 runs on main now.
- 2026-12-28T16:00Z done
- 2026-12-28T16:00Z On main with the 63rd (0076a2596): every file of this task compared with 7b1346a1e, the same but for later additions of T772. The branch is pushed and clean, and the listener has ended.
  - The worktree is still there: tools/folders keeps it while this task is in progress. It can go when the Kit coordinator has marked the task done.

## Result

On main with the 63rd build. A row of a table or a list and a tile of the icon grid draw an icon in colors, such as a folder or a kind of file, at 16, 64 and 96 points. Files takes it up under T1126.
