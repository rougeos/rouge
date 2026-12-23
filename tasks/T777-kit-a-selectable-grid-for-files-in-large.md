---
id: T777
title: Kit — A selectable grid for Files in large icon view
status: in-progress
owner: t642-table-pictures
area: kit
created: 2026-12-23
updated: 2026-12-23T11:59Z
parent: T775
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
