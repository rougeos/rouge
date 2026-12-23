---
id: T775
title: Files — Switch between large icons, list and columns
status: in-progress
owner: Files actions agent
area: apps
created: 2026-12-23
updated: 2026-12-23T11:57Z
parent: T117
---

## Goal

The owner, 2026-12-23

“For the files app: let’s build multiple different views. I’m thinking big icons, list, and columns. But unlike macOS, we won’t allow free layout in icon mode.”

Use the same folder, selection and search across three views. Large icons follow the current sort in a grid that reflows with the window. Keep the existing list. Try adjacent columns for browsing nested folders. Start with a single interactive design round using generated files.

## Done when

- [ ] Show all three views in the same Files window. Check switching with a selection, a search and a nested folder. Review keyboard, resize and toolbar behavior with the owner in the design round.
- [ ] Connect all three views to the real directory listing, exact filename keys and shared navigation. Keep icon placement automatic with no saved coordinates. Keep selection, Quick Look and commands consistent.
- [ ] Verify approved interactions and window restoration, large folders and live changes. Land on verified checks for both architectures and check the installed app.

## Log

- 2026-12-23T11:55Z started: Coordinating the switch and grid with the T776 columns sample in the same Files window. Start from the list and generated fixtures. T777 covers the reusable grid.
- 2026-12-23T11:57Z started: Coordinating one Files sample with the T776 columns and the Kit T777 grid. Both views use the sorted and filtered rows, exact selection keys and existing history. No free placement.
- 2026-12-23T11:57Z Agreed T776 FilesColumns props and shared sorter with the columns agent. Asked Kit for an accessible grid with row keys, visible rows, picture and icon, reveal, selection and double click. Using the current toolbar’s SegmentedControl and the existing Files list. Same 9e2d8aa29 Files and canvas base as T771.
