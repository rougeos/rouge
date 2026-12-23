---
id: T642
title: Table — Show thumbnails for visible image rows in Files
status: in-progress
owner: t642-table-pictures
area: kit
created: 2026-12-23
updated: 2026-12-23T06:29Z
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

## Log

- 2026-12-23T06:16Z assigned: t642-table-pictures
- 2026-12-23T06:16Z started
- 2026-12-23T06:25Z Resumed after the usage limit. Work branch kit/t642-table-pictures, cut from origin/main at f048feac5.
  - Read the table, the template list, the image element and the protocol. Findings for the design:
  - Template rows may hold views, texts and icons only, so no picture can be drawn in a table row today.
  - The core already reports a template list's visible rows (the range event). The table does not pass it on.
  - The renderer already draws decoded RGBA pixels fitted to a box. No renderer patch is needed.
- 2026-12-23T06:25Z Sent the design to the kit coordinator. It proposes a decoded picture that the app hands over once and the table refers to by its identity, drawn in the icon's 16 pt box.
  - It also proposes a callback with the keys of the rows in view.
  - The rows-in-view callback comes first, in JavaScript only. The picture column needs the core and the native module.
  - Waiting for the coordinator's answer before building.
- 2026-12-23T06:26Z The design is accepted by the coordinator and its shape sent to the apps side: Table.onRowsInView (keys of the rows in view, at most once a frame; JavaScript only, landed first by itself), then TableColumn.picture giving a DecodedImage (RGBA8 pixels the app already holds, the object as the handle, crossing to the native side once), drawn fitted in the icon's box with the icon as the fallback. The same pixels path goes into the Image element. No renderer patch.
  - The coordinator's conditions: the copies of a large picture designed and measured now, a bound on total bytes, every size checked as untrusted data, no decoding of any format on this path.
- 2026-12-23T06:26Z The coordinator accepted the design, with conditions:
  - Pixels go through the Image element as well as the table, held once on the native side, with a limit on total bytes.
  - Pixel sizes from the other process are checked as untrusted data.
  - Color space can be added later as a field.
  - The comparison prop pictureLook is for comparison only.
  - Starting step a: onRowsInView, in JavaScript only.
- 2026-12-23T06:29Z Resumed after a restart of the session. The worktree is intact and nothing was pushed yet.
  - onRowsInView is written in the table and type-checks. Its behaviour part comes next.
