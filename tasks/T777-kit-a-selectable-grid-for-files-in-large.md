---
id: T777
title: Kit — A selectable grid for Files in large icon view
status: done
owner: t642-table-pictures
area: kit
created: 2026-12-23
updated: 2026-12-28T15:15Z
parent: T775
preview: canvas kit/t777-grid-main: Icon grid; Icon grid: a selected item (compare); Icon grid: sizes (compare); Icon grid: widths and long names
---

## Goal

Files needs an ordered grid of large folder and file icons, thumbnail images and names. A wider window fits more items on each line. A narrower window reflows the same order. A person cannot position individual icons.

Use stable keys and the existing selection and activation conventions. Coordinate the smallest reusable control with Apps for the initial design round. Keep sorting and file behavior in Files.

## Done when

- [x] Give Apps an interface for a keyboard-accessible grid with pointer selection, double-click activation, visible keys for thumbnails and focus that follows a selected item through resize.
- [x] Check long labels, missing images, resize, scrolling and large folders without building every element upfront. Verify the shared control with Files after design review.

## Log

- 2026-12-23T11:57Z assigned: t642-table-pictures
- 2026-12-23T11:57Z Given to the agent that built the table's pictures.
  - For the design round, a first candidate on a branch, drawn in the canvas with made-up files, that Files' sample can import: the grid's line is a row of a template list with as many places as fit, so that only what is near the view is built.
  - Its interface follows the table's: a label, items, a key, a title, an icon or a picture, selected keys, reveal, onSelectionChange, onOpen, and the keys in view.
  - Not decided until the owner has seen it: the sizes, the space between the tiles, how a long name is cut, and how a selected tile looks.
- 2026-12-23T11:59Z started
- 2026-12-23T12:00Z The candidate's types are with the Files agent: IconGrid, its props named and meaning as the Table's.
  - Found: nothing in the kit tells a component that its width changed, and a grid needs that to reflow; and the Table cuts a name at its end, nothing cuts in the middle.
  - Started on kit/t777-grid, TypeScript only for the design round.
- 2026-12-23T12:09Z preview: canvas kit/t777-grid: Icon grid; Icon grid: a selected item (compare); Icon grid: sizes (compare); Icon grid: widths and long names
- 2026-12-23T12:09Z The candidate for the design round is pushed: 385b19004 on kit/t777-grid, no Rust in it.
  - IconGrid takes what the table takes (items, keys, icons, pictures, selection, reveal, contentKey, items in view). A line of the grid is a row of a template list, so only the lines near the view are built.
  - Arrows go in both directions, Shift and Command select as in the table, and typing selects by name. Home, End and the page keys scroll, as in the table. There is one selection model: selection.ts and useSelectable learned lines of several items.
  - Checked: types clean; the 8 selection tests pass, 3 of them new, for the arrows in a grid; four canvas entries drawn off screen in light and dark, five of the eight pictures looked at.
  - Not tried yet: a live window, so keys, pointer, scrolling and a change of width by hand. Their checks come after the owner's word on the look.
  - Two limits. Nothing in the kit cuts a text in its middle (the table cuts at the end too); the entry shows a stand-in by a count of characters. No event tells a component its width changed, so a hidden list measures it and the lines follow a frame or two late.
  - Later steps: laying out the lines in the core, which needs Rust; dragging a rectangle over items; a press on the empty area that clears the selection; more than 24 items a line.
- 2026-12-23T12:16Z 6cc395e80: the grid's selection is in the accent while it has the focus, by default, as every list's now is; a disabled item's icon or picture fades with its name. Types clean, drawn off screen again.
- 2026-12-23T16:33Z Apps asked for the grid on today's main, with the cursor an app controls and Space for Quick Look, to combine the design samples of T775 and T776.
  - It goes on a branch of its own, kit/t777-grid-main; the preview on kit/t777-grid stays as it is.
- 2026-12-23T16:34Z The grid on today's main is pushed: 985fe5e3f on kit/t777-grid-main, sent to Apps for the samples of T775 and T776. The preview branch is unchanged, and so are the grid's props.
  - From main it takes the cursor that follows an app's selection, and Space, which goes on to the window's commands.
  - Fixed on the way: a picture that arrives in a map the app keeps is now shown, as in the table; four breaches of the component rules in the grid's own files.
  - Types clean; 127 plain tests of the components pass, three of them the grid's keys.
  - Not checked: it is not drawn since the merge, and keys, pointer, Space and a change of width have not been tried in a live window. Those checks come after the owner's word on the look.
- 2026-12-23T16:54Z blocked: waits behind T642, whose look is with the owner; the candidate is drawn, and Apps has it on main's state (985fe5e3f)
- 2026-12-26T10:02Z Reviewed the dock's folder grid (T780) for its author, which borrows this tile.
  - To take over here from it: a name cut in the middle of its two lines, and the pictures' corner and thin line the owner settled for rows in T642.
- 2026-12-26T10:04Z From the dock's folder grid (T780): its tiles are now 112 wide with 8 at the sides at a 48 pt icon, so 96 for a name and at least 16 between two names. Of its twelve invented names, four were cut inside a word at 96 wide, two at 112.
  - Mine is 96 wide at that size. To try at 112 before the owner sees this grid, so that the two agree.
- 2026-12-26T10:20Z From the dock's round (T780), agreed with the coordinator: after the owner has answered both, the tile is stated once in the library, for this grid and the folder in the dock.
  - Iteration 2 of the dock differs from this tile in one thing: 112 wide with 8 at the sides for a 48 pt icon, where this has 96 and 4. Two names are then never closer than 16.
- 2026-12-26T12:11Z T642 has landed, so this goes on: the grid is brought to today's main for its round with the owner. It takes from main the real cut in a name's middle (T861), and the pictures' corner and line the owner settled for rows.
- 2026-12-26T12:14Z preview: canvas kit/t777-grid-main: Icon grid; Icon grid: a selected item (compare); Icon grid: sizes (compare); Icon grid: widths and long names
- 2026-12-26T12:14Z The grid is on today's main at 2566d3e36, kit/t777-grid-main, with what the owner asked for in T775's thread this morning: "The icon view needs a border/rounded corner on images like a different agent has been building for images at small size."
  - Pictures have a 4 pt corner and the rows' thin line, at each picture's own shape.
  - A long name is cut in its middle, over two lines, and shown whole in a tooltip.
  - Tiles are 112, 128 and 144 pt wide at icons of 48, 64 and 96; the first is the dock folder's.
  - Checked: types, 193 plain tests, four entries drawn in light and dark, five of the eight pictures looked at. Not tried in a live window: keys, pointer, Space, a change of width.
  - Open for the owner, in T775's round: one shape behind a selected item, on which a folder of one ink turns black, or one behind the icon and one behind the name, where the folder keeps its color.
- 2026-12-26T12:14Z blocked: the owner sees the grid in Files' round (T775); Apps has the new state (2566d3e36)
- 2026-12-27T03:33Z The owner in T775, 2026-12-27: "In icon mode, I think the pill around the name is too small, let's match the hight of the table mode item."
  - d5282ec21 on kit/t777-grid-main does that, in iconGrid.tsx alone. The shape behind a one-line name is 24 pt, a List row's height; behind a two-line name it is 40. Both are measured in the drawings, light and dark.
  - Names wrap and are cut as before, and selecting an item moves nothing. A line of items is 4 pt taller than before.
  - Checked: types, 193 plain tests, the four entries drawn and two of the pictures looked at. Not tried in a live window.
  - For the dock's folder (T780), which borrows this tile: its name's shape and its line height would change the same way once the tile is stated once in the library.
- 2026-12-27T03:33Z blocked: the owner sees the taller name shape in Files' round (T775); Apps has d5282ec21
- 2026-12-27T03:38Z Apps compared d5282ec21 with Files' own List: the heights match, 24 pt for one line and 40 for two, at three window widths, in light and dark and at both scales. Clearing the selection moves nothing.
  - It is with the owner as iteration 6 of T775.
- 2026-12-28T12:56Z The owner, 28 December 2026, in T775 iteration 6 using d5282ec21 on the grid
  - “Ok that's good. Ship it.”
  - The height and spacing are approved. Apps will check real folders in T775 with the shared grid.
- 2026-12-28T12:58Z started
- 2026-12-28T13:02Z The T775 iteration 6 canvas at d12955fde initializes selectedLook to parts (Icon and name), with separate highlights. The owner approved that 24 pt selected name. Preserve parts if the comparison prop goes away.
- 2026-12-28T13:02Z The one look of a selected item is "parts": a shape behind the icon and one behind the name, which the owner approved in T775's iteration 6.
  - The other drawing and the prop `selectedLook` go. Apps is told.
- 2026-12-28T13:03Z Took over from t642-table-pictures. Merged main and the 57th build. The approved drawing (T775 iteration 6, 'Icon and name') is the grid's one look; selectedLook and the other drawing are gone (kit-coordinator agreed). Added: a press on empty ground clears the selection; items say pressSelects, disabled and Open to a screen reader. Types clean, 216 plain tests pass.
- 2026-12-28T13:08Z T775 integration at a3314d774 exposes Open to assistive technology on every tile. Try one folder and one regular file in Files. Only the folder has a working Open action today.
  - Can the grid take Table’s isOpenable predicate and omit Open from the other tiles? Files already rejects presses on those keys.
- 2026-12-28T14:15Z Behavior part and picture repairs on kit/t777-grid-main.
  - Head the joint run takes: 6dc0a37ff; da25d67b1 adds one test-only commit (two walking loops in the check are bounded).
  - Under our compositor on a hosted arm64 runner: the grid's part 63 pass 0 fail (gh-52308850633), before the three repairs.
  - Faults: 34 tried over three jobs, 33 turned a check red; the one that did not (the grid taking focus on a press of the empty ground) shows the line is redundant, since the core focuses on the press. To be removed with T2382.
  - Pictures at both scales (gh-52312113507): all picture checks pass; looked at the selected item (light, dark), sizes (dark) and widths (light) from the run before the repairs.
  - Not run here: x86_64, the first-frame check with the new moving ids, the whole suites (the joint run).
- 2026-12-28T14:15Z Correction: the faults number 33, not 34; 32 turned a check red and one (focus) did not.
- 2026-12-28T14:25Z Kit coordinator: on main in the 61st build (9c063b5c6). Two canvas entries still fail the first-frame check for how they are declared; repaired in the 63rd. T2395 is the cause itself.
- 2026-12-28T14:39Z First-frame check: the two failures at scale 2 were the check's: it left the declared elements' rectangles in points, not device pixels. Fixed in tests/lib/frames.py (bdbb311eb, branch kit/t777-frames, on kit/joint-62). The four entries pass at scale 1 and 2 (gh-52316670699).
- 2026-12-28T14:40Z Kit coordinator: on main in the 61st and 62nd builds (9c063b5c6, 00733f960). Its check of the first frame is repaired for the 63rd (bdbb311eb): it measured in the wrong unit on a screen with a scale of two.
- 2026-12-28T15:15Z unblocked
- 2026-12-28T15:15Z checked: Give Apps an interface for a keyboard-accessible grid with pointer selection, double-click activation, visible keys for thumbnails and focus that follows a selected item through resize.
- 2026-12-28T15:15Z checked: Check long labels, missing images, resize, scrolling and large folders without building every element upfront. Verify the shared control with Files after design review.
- 2026-12-28T15:15Z done

## Result

The library has a grid of icons, and Files uses it for its icon view. It is on main since the 61st build (9c063b5c6).

The owner approved the taller selected name in T775 on 2026-12-28 at 11:00Z: "Ok that's good. Ship it."

Files' own checks with it passed on both processors on main at the 62nd build: 100 lines, with the change of views, live changes and what is restored.

The first frame of a grid that opens at a place further down is T2395. The icons drawn in color come with T2386.
