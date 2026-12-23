---
id: T642
title: Table — Show thumbnails for visible image rows in Files
status: in-progress
owner: t642-table-pictures
area: kit
created: 2026-12-23
updated: 2026-12-23T11:31Z
blocked: waiting for the owner's answer
waiting: the owner
parent: T524
preview: canvas kit/t642-table-pictures: Table: pictures in rows, their edge (compare)
---

## Goal

In the Files table, show a folder icon for Documents and a file icon for an image until its thumbnail arrives. Replace only that icon with the picture and leave the row size unchanged.

TableColumn.icon accepts glyphs only. Files cannot give the first column an image or learn which rows are visible, so it cannot prioritize those thumbnails.

Please provide a way to show an already decoded picture in the icon slot and request only visible rows. A sample image is enough to unblock the preview. OS T640 covers decoder confinement separately.

## Choice

Small pictures can now stand in the place of a file's icon in a table's rows (Files' thumbnails will use this). What should a picture's edge look like?

Open Preview shows the three side by side, in light and in dark.

(a) No edge: a white or black picture can melt into the row behind it.
(b) Rounded corners, 3 points: softer, but the same melting.
(c) Rounded corners and a thin line around: every picture stands out from its row. A picture with a transparent background gets a line around its whole box too.

1. No edge, as today
2. Rounded corners
3. Rounded corners and a thin line (my pick)

Lean: 3

## Done when

- [x] A sample picture draws at the correct aspect ratio in the existing icon space. The regular icon stays if the image is missing or fails.
- [x] Support bounded work on visible rows as the table opens, scrolls, resizes, sorts and changes folders. Keep row identity, selection and keyboard navigation intact.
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
- 2026-12-23T07:31Z For the coordinator to place, both found by reading and neither run:
  - 1. A web view whose source changes in a box that keeps its size.
  - What: the new source is never told its size, so its producer draws at none, or at the last it had. The same for a new element under the same test id in the same box.
  - Where: kit/crates/backend-rune/src/surface.rs, element(): on_layout_any calls laid_out on the source of that build, and the renderer tells a box once per element name. A box kept by name, as image.rs now does (BOXES), would do.
  - How it shows: two pages swapped in one place (tabs): the second stays blank until the window is resized.
  - 2. An overlay opened from inside a popup, replacing another in one commit against the same anchor and side (T535, behind its switch).
  - What: its zero-size watch has no name of its own, so it takes the old one's place and is told nothing: the popup never learns where its anchor is. Narrower than I first said: an overlay of the window itself reads its anchor's place from the last layout (popups.rs, 'anchored-at-view') and is safe.
  - Where: kit/crates/backend-rune/src/overlay.rs, attach(), the watch given to popups::want. A name from the overlay's own node, as its stand-in has (kit-at-ID), would do.
  - How it shows: the second submenu does not open; KIT traces 'overlay-step ... no-anchor'.
- 2026-12-23T07:37Z Pushed a5f903197. The border over a picture is seen in the canvas entries now; the compared hairline is the see-through line token, so that a thin strip is not hidden under it.
  - Waiting: the remote checks of the merged branch (20261223-072827-868c) are 8th in the line of 9.
- 2026-12-23T07:42Z The coordinator's full run (51277828400: arm64, x86_64, macOS) is going on a5f903197. The queued remote job of the same checks (20261223-072827-868c) was stopped before it began, at the coordinator's word: it gave no result.
  - The branch's head is 6d58b100a, the same work with main merged in; pushed after that run began, which it did not cancel.
- 2026-12-23T07:55Z The hosted run on a5f903197 (51277828400): unit-pictures is red with 3 FAILs, one row of the compare entry ('Lighthouse' on the accent, dark, scale 1: text -1.5 pt off center).
  - Cause: the check, not the row. It tells an icon from a letter by its width, 10 pt or more; a tall picture is 8 pt wide, so its ink was read as the row's text. The text alone is 0.19 to 0.3 pt off, as in every other row.
  - Fix, in packages/components/test/checks.mjs: with no icon found, the row is measured from where the tree says its text starts. With the tree moved by 1 pt the check fails on all 12 of those rows.
  - A Mac build that my picture command queued by itself is stopped.
- 2026-12-23T08:01Z Run 51277828400 on a5f903197 ended: arm64 and macOS green but for unit-pictures. The 40 checks of the two new parts passed, the border's among them.
  - Not judged by it: scale 2, the prototypes, the Tasks app and the examples (the job stops at its first red step), and x86_64 (it starts only after a green arm64).
  - The check's fix has a test that must fail when a row's text is 1 pt low, with an icon, with a picture 8 pt wide and with neither. Over the pictures of two hosted runs it turns the red ones green and leaves 341 other entries green.
  - Committed, not pushed: it goes up with main once T672 has landed, for one full run.
- 2026-12-23T08:18Z Main is merged in with T672 (landed as 44b754031), and the check's fix is pushed: head 632603607, 33 files, +1773 -52 against main. The coordinator is asked for the full run on it.
  - Checked on this head: types, the shard list, the react package's 42 tests, the picture check's own tests. Nothing native has run on it yet.
- 2026-12-23T08:44Z The full run on the final head 632603607 (51285010459): every arm64 job and macOS passed. x86_64 has started and is not read yet.
  - unit-pictures: 995 passed, 0 failed; it judged scale 2, the prototypes, the Tasks app and the examples this time.
  - The two new parts: 44 checks passed (I wrote 40 for the run before; it was 44 there too).
  - Both entries as Linux drew them at scale 2 are looked at: the same as on the Mac, the hairline seen around the night sky and the badge.
  - Left for the coordinator: x86_64's result, landing, and the owner's choice of a picture's edge (none is the default).
- 2026-12-23T08:45Z The coordinator looked at the run's own pictures of both entries, 2026-12-23: scale 2, one in light, one in dark.
  - No row is taller and no text moves, in all three row sizes. A refused picture and one that has not arrived keep the icon.
  - The edge is a real choice. Without a line, a white page on a light table shows only its text, and a night sky on a dark one nearly disappears. With the line both are seen, but a transparent picture gets a square around it.
  - The owner is asked when this is on main, so that the preview opens at once.
- 2026-12-23T08:54Z The head 632603607 is in the coordinator's joint tree (49e70324d), whose full run is going. Its join of this task's part with T590's in the batch is read and right; nothing was run on it here.
  - This branch's own run (51285010459): arm64 and macOS green, x86_64's build green, its six test jobs still going at 08:54 UTC.
- 2026-12-23T09:06Z The full run on 632603607 (51285010459) passed on every job: arm64, x86_64 and macOS. This task's work is not on main yet; it is in the coordinator's joint tree (49e70324d).
- 2026-12-23T09:48Z checked: A sample picture draws at the correct aspect ratio in the existing icon space. The regular icon stays if the image is missing or fails.
- 2026-12-23T09:48Z checked: Support bounded work on visible rows as the table opens, scrolls, resizes, sorts and changes folders. Keep row identity, selection and keyboard navigation intact.
- 2026-12-23T09:48Z preview: canvas kit/t642-table-pictures: Table: pictures in rows, their edge (compare)
- 2026-12-23T09:49Z asked: Small pictures can now stand in the place of a file's icon in a table's rows (Files' thumbnails will use this). What should a picture's edge look like? Open Preview shows the three side by side, in light and in dark. (a) No edge: a white or black picture can melt into the row behind it. (b) Rounded corners, 3 points: softer, but the same melting. (c) Rounded corners and a thin line around: every picture stands out from its row. A picture with a transparent background gets a line around its whole box too. (1: No edge, as today; 2: Rounded corners; 3: Rounded corners and a thin line (my pick))
- 2026-12-23T09:49Z On main as 4715f1182, from run 51291503298: table pictures 26 checks and decoded pixels 18 checks pass on both architectures. Apps told, with the revision, for T524.
- 2026-12-23T11:31Z The preview's branch has the canvas's zoom fix from main (T674): a1d84c4f0, types clean. No preview window was open; the next opening has it.
