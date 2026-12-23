---
id: T642
title: Table — Show thumbnails for visible image rows in Files
status: in-progress
owner: t642-table-pictures
area: kit
created: 2026-12-23
updated: 2026-12-23T07:28Z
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
- 2026-12-23T06:30Z Step a pushed to kit/t642-table-pictures at a326226bf: onRowsInView, its behaviour part table-in-view (shard 1), the protocol and changes entries.
  - The core's range leaves out the 8 pt inset above the rows, so a row whose last few points show at the top was missing from it. The table now starts one row earlier.
  - Remote run 20261223-063052-c902 checks the new part, the range and table-columns parts, and the unit tests.
- 2026-12-23T06:36Z Step a told to the coordinator at a326226bf: remote run c902 green for table-in-view, range and table-columns (59 PASS, 0 FAIL). The tables part and the unit tests are still running in 9499.
  - Step b started: the core's store of decoded pixels, the image element's pixels source and the template row's image are written, not compiled yet.
- 2026-12-23T06:39Z Run 9499 at a326226bf: the tables part is green (50 PASS, 0 FAIL). npm test fails on one test of apps/files (byte names on Linux), which this branch does not touch; the same test is being run on main to compare.
  - The coordinator accepted DecodedImage as a class, made by a function that answers the picture or a failure, with its bytes told to the JavaScript engine as external memory.
- 2026-12-23T06:40Z The failing test of apps/files fails the same way on main at a73f240c02 on the remote machine (run 2deb): not of this branch. Step a has nothing left open on this side.
  - Step b: decoded pixels are now held by whoever draws them (a batch on its way, an element, a list's record), so letting go of a picture can never leave one on screen without its pixels.
- 2026-12-23T06:44Z Step b written, not checked: decoded pixels in the core, the backend, the native module, the Image element and the table's picture column, with two canvas entries painted in code. The Mac's native module waits behind two other builds for the shared lock; the core's tests and the lints run on the remote machine meanwhile.
- 2026-12-23T06:57Z Step b runs: 20261223-064723-66dd (Linux, remote): the core's tests pass; images, template, table-columns and table-in-view pass; pictures in rows are fitted, centered and on screen as asked, one record sent for one that arrives, the replaced picture's pixels gone.
  - Measured: a page of 2000 by 3000 (24 MB) shown costs two copies with every painter, the core's and the painter's. 200 pictures of 4 MiB dropped with no release: none refused, never more than about 40 MiB held.
  - The Mac's native module is next in the shared lock's line; the pictures to look at wait for it.
- 2026-12-23T07:19Z The coordinator, 2026-12-23: step a landed on main as 9d9100b6, after reading run 51267735463 (both processors, no failure): a table tells its app which rows are in view.
  - Step b, the pictures inside rows, follows T672.
- 2026-12-23T07:21Z Run 20261223-065715-26d9 (Linux, remote): table-pictures, decoded-pixels, tables and range pass, 0 FAIL.
  - Pictures' costs are in docs/images.md: 2000 by 3000 is two copies while shown (ours and the renderer's), 32 by 32 is 4.5 KiB held.
  - Waiting: the off-screen pictures of the canvas entries wait for the Mac's shared build lock, about 5 minutes so far. The module is built and current; the lock is taken before that is looked at. A look before the lock would let every such preview pass.
- 2026-12-23T07:28Z The canvas entries are drawn and looked at, at scale 1 and 2, light and dark: each picture is whole, sharp and centered at its own shape; no row and no text moved; the folder, the refused and the missing one keep their icons; a selection leaves the pictures' colors.
  - One fault seen there: the 'outlined' look showed no hairline, because a picture was drawn over its element's own border. True of every Image with a border. Fixed: the border goes over the picture, along its edge; a check reads it.
  - T672's fix and main are merged in. The checks and the Mac's module for the new pictures are started.
