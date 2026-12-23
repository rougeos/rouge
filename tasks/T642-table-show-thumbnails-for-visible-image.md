---
id: T642
title: Table — Show thumbnails for visible image rows in Files
status: queued
owner: unassigned
area: kit
created: 2026-12-23
updated: 2026-12-23T06:15Z
parent: T524
---

## Goal

In the Files table, show a folder icon for Documents and a file icon for an image until its thumbnail arrives. Replace only that icon with the picture and leave the row size unchanged.

TableColumn.icon accepts glyphs only. Files cannot give the first column an image or learn which rows are visible, so it cannot prioritize those thumbnails.

Please provide a way to show an already decoded picture in the icon slot and request only visible rows. A sample image is enough to unblock the preview. OS T640 covers decoder confinement separately.

## Done when

- [ ] A sample picture draws at the correct aspect ratio in the existing icon space. The regular icon stays if the image is missing or fails.
- [ ] Support bounded work on visible rows as the table opens, scrolls, resizes, sorts and changes folders. Keep row identity, selection and keyboard navigation intact.
- [ ] Tell Apps the supported API and revision to use for T524.
