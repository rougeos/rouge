---
id: T2797
title: IconGrid — Announce the number of available items when focus returns
status: in-progress
owner: Kit reader agent
area: kit
created: 2026-12-30
updated: 2026-12-30T15:01Z
parent: T1105
---

## Goal

In Files, open a folder containing two folders and one document in Large Icons. Select two items. Press Shift+Tab and then Tab. On arm64 image 31 with desktop 77, Orca 51.2 says “2 chosen” and “List with 1 available item”. With a single selection it also says one item is available.

Files uses the shared IconGrid in apps/files/src/filesIcons.tsx. AT-SPI gives the list box a set size of three. Its only direct child is a panel containing three enabled, sensitive list items. The installed reader counts sensitive direct children. This leaves a person unable to tell how many items the folder holds.

## Done when

- [ ] Check the public accessibility tree and what Orca says for one and three available items in IconGrid.
- [ ] Ensure a return to three items gives the correct available count and announces two chosen once. Keep arrow selection, item names and positions working.

## Log

- 2026-12-30T15:00Z assigned: Kit reader agent
- 2026-12-30T15:01Z started
