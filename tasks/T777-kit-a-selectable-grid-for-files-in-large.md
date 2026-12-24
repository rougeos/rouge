---
id: T777
title: Kit — A selectable grid for Files in large icon view
status: in-progress
owner: t642-table-pictures
area: kit
created: 2026-12-23
updated: 2026-12-23T16:54Z
blocked: waits behind T642, whose look is with the owner; the candidate is drawn, and Apps has it on main's state (985fe5e3f)
parent: T775
preview: canvas kit/t777-grid: Icon grid; Icon grid: a selected item (compare); Icon grid: sizes (compare); Icon grid: widths and long names
---

## Goal

Files needs an ordered grid of large folder and file icons, thumbnail images and names. A wider window fits more items on each line. A narrower window reflows the same order. A person cannot position individual icons.

Use stable keys and the existing selection and activation conventions. Coordinate the smallest reusable control with Apps for the initial design round. Keep sorting and file behavior in Files.

## Done when

- [ ] Give Apps an interface for a keyboard-accessible grid with pointer selection, double-click activation, visible keys for thumbnails and focus that follows a selected item through resize.
- [ ] Check long labels, missing images, resize, scrolling and large folders without building every element upfront. Verify the shared control with Files after design review.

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
