---
id: T642
title: Table — Show thumbnails for visible image rows in Files
status: done
owner: t642-table-pictures
area: kit
created: 2026-12-23
updated: 2026-12-26T12:35Z
parent: T524
preview: canvas kit/t642-table-pictures: Table: pictures in rows; Lists: the selection follows the focus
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

## Answer

- 2026-12-26T08:37Z option 3: Rounded corners and a thin line (my pick)

## Thread

- 2026-12-23T12:04Z owner: Yes for accent. But only when that panel has focus (it acts like the focus ring on other controls). And yes for the outlined look for images.
  - I feel like icons and images could maybe take just a little more space in the rows. What's the row size and what's the icon size right now?
- 2026-12-23T12:04Z agent, state: seen
- 2026-12-23T12:05Z agent, state: answering, then the sizes on screen in a few minutes
- 2026-12-23T12:05Z agent: In the rows you are looking at, the row is 24 pt and the icon 16. Files today has rows of 26 pt, with the same 16 pt icon.
  - A picture takes the icon's box, so a wide one is only about 10 pt tall: that is why they look small.
  - Next, in this window in a few minutes: 16, 18 and 20 pt side by side in rows of 26, all with the outline, and the accent only on the side that has the focus.
- 2026-12-23T12:08Z agent, iteration 1: The sizes are ready. The window was closed in the meantime, so press Open Preview again: the entry is "Table: icon and picture size (compare)".
  - What is there: icons and pictures of 16, 18 and 20 pt in rows of 26 pt, as Files has them, all with the outline.
  - The selection is in the accent in the upper tables, which have the focus, and gray in the lower ones, which do not.
  - A correction: my note in the first preview said the outline follows the picture's own shape. It does not: it is around the square, as you saw it. A wide or tall picture has some empty space inside it.
  - Your turn: which size (I would take 20: it still leaves 3 pt above and below), and should the outline stay around the square or go around the picture itself?
- 2026-12-23T12:15Z agent, iteration 2: The accent is now every list's and table's own look, not only Files': the selection is in the accent where the keyboard is, and gray elsewhere. Sidebars keep their gray.
  - To look at: "Lists: the selection follows the focus", with Messages' list and Files' table side by side. The last pair is live: click in one, then in the other.
  - Your turn: does that hold for every list? Still open from before: icons and pictures of 16, 18 or 20 pt, and the outline around the square or around the picture itself.
- 2026-12-23T14:36Z owner: Let's keep 16 for now. But you seem to have a bug where the border is always drawn as a square and doesn't follow the image aspect ratio.
- 2026-12-23T14:36Z agent, state: seen
- 2026-12-23T14:36Z agent, state: 16 pt it is; making the outline follow the picture's shape
- 2026-12-23T15:00Z agent, iteration 3: The border follows each picture's shape again: a wide one, a tall one and a strip each have their own outline.
  - It was my fault: the size I had set to compare 16, 18 and 20 pt also made the border square. That comparison is gone, and icons and pictures stay at 16 pt.
  - Every picture in a row now has this outline by itself.
  - To look at: "Table: pictures in rows", in three row heights; and "Lists: the selection follows the focus", where you can click in one list and then in the other, or press Tab.
  - Is the look right now, for the pictures and for the accent in every list and table that has the focus?
- 2026-12-26T08:37Z owner: - Accent color logic is good (3rd example, where the accent color is only used where the focus actually is).
  - Picture previews are good.
  - Which of small/regular/large is currently used in the other files app work? Is it regular?
- 2026-12-26T08:37Z agent, state: seen
- 2026-12-26T08:37Z agent: Yes, regular, with one difference: Files sets its rows to 26 pt, and regular is 24.
  - The text (13 pt) and the icons and pictures (16 pt) are the same as in the regular example.
  - On December 17 you chose 24 pt for tables. I would bring Files to 24 as well, so that it is simply regular. Shall we, or do you prefer 26 there?
  - The accent and the pictures stay as you see them. I am now bringing them up to date with main and running the checks.
- 2026-12-26T08:43Z owner: Yes, let's move to the standard 24. Ship it.
- 2026-12-26T08:43Z agent, state: seen
- 2026-12-26T08:44Z agent: Files goes to the standard 24, and the rest ships as you saw it, once its checks are through.

## Done when

- [x] A sample picture draws at the correct aspect ratio in the existing icon space. The regular icon stays if the image is missing or fails.
- [x] Support bounded work on visible rows as the table opens, scrolls, resizes, sorts and changes folders. Keep row identity, selection and keyboard navigation intact.
- [x] Tell Apps the supported API and revision to use for T524.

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
- 2026-12-23T12:02Z The owner opened the preview: the compare entry of the picture's edge is on screen since 12:00Z, no error. Opening it made a native module, since main had been merged into the branch after the last one. Waiting on the thread.
- 2026-12-23T12:05Z The owner, 2026-12-23, in the thread, on the picture's edge and the selection:
  - "Yes for accent. But only when that panel has focus (it acts like the focus ring on other controls). And yes for the outlined look for images."
  - "I feel like icons and images could maybe take just a little more space in the rows. What's the row size and what's the icon size right now?"
  - Answered: 24 pt and 16 pt in the entry; 26 and 16 in Files. Next: 16, 18 and 20 pt to compare.
- 2026-12-23T12:08Z preview: canvas kit/t642-table-pictures: Table: icon and picture size (compare); Table: pictures in rows, their edge (compare)
- 2026-12-23T12:08Z Iteration posted: 16, 18 and 20 pt to compare, in rows of 26 pt (ca12c3806 on kit/t642-table-pictures, types clean, looked at off screen in light and dark).
  - Found while drawing it: the outline is around the 16 pt box, not around the fitted picture, though the first entry's note and two documents on main said the picture. The texts are corrected on the branch. The owner is asked which of the two they want.
  - The outline around the picture itself is not built.
- 2026-12-23T12:15Z preview: canvas kit/t642-table-pictures: Table: icon and picture size (compare); Lists: the selection follows the focus; Table: pictures in rows, their edge (compare)
- 2026-12-23T12:15Z On the kit coordinator's word, the owner's accent is the default of every List and Table: 6dea159c4. A look that an app names stays, and a sidebar stays gray.
  - An entry shows a list and a table side by side, each with the focus in turn; looked at in light and dark, off screen.
  - Two ring checks were about the gray look but named none: they name it now. One of them counts yellow pixels, so on an accent row it would have passed with no ring at all.
  - Two new cases check a list and a table that name no look. They have not run yet, nor has any behaviour check on this commit.
  - The Tasks app's own list names gray, so it stays gray.
- 2026-12-23T14:36Z The owner, 2026-12-23, in the thread: "Let's keep 16 for now. But you seem to have a bug where the border is always drawn as a square and doesn't follow the image aspect ratio."
  - So: icons and pictures stay at 16 pt, and the outline goes around the picture itself.
  - On the accent as every list's look they said nothing against it, and nothing for it.
- 2026-12-23T14:52Z On it again after the restart. The square outline the owner saw is a bug of mine, now understood.
  - To compare 16, 18 and 20 pt I gave the picture a size of its own, which overrides the one the core fits to the picture's shape. Without it the outline follows each picture again; drawn and looked at.
  - So the first entry's note and the two documents on main were right, and my correction of them on the branch was wrong. It goes, with the size comparison.
- 2026-12-23T15:00Z preview: canvas kit/t642-table-pictures: Table: pictures in rows; Lists: the selection follows the focus
- 2026-12-23T15:00Z The owner's two answers are in the branch (head 4b5636ca0).
  - The owner, 14:36Z: "Let's keep 16 for now. But you seem to have a bug where the border is always drawn as a square and doesn't follow the image aspect ratio."
  - The border follows the picture's shape; looked at off screen in light and dark, on gray and on the accent. Types clean, the package's plain tests pass.
  - The comparisons and their settings are removed, and the documents say again what main says.
  - Waiting for the owner's word that the look is right; then main is merged in and the checks run.
- 2026-12-24T02:01Z The check of what small pictures leave (decoded-pixels.small.gone) was red once on the sixth tree, with nothing kept: what is in use is 0.32 to 0.44 MiB on it and on main, 80 turns.
  - The process's own figure moves by itself since the checks start an app with two memory pools, as the image does: 0 to 5.4 MiB in 10 turns, against 0.4 to 0.7 with the usual number, in turns in one job (gh-51486422504).
  - The check now judges what is in use, at most 1 MiB; a planted leak fails it, which the old limit of 8 would have let through.
- 2026-12-26T08:37Z answered: option 3 (Rounded corners and a thin line (my pick))
- 2026-12-26T08:37Z The owner declared the look right, on iteration 3 (2026-12-26T08:37Z).
  - "Accent color logic is good (3rd example, where the accent color is only used where the focus actually is)."
  - "Picture previews are good."
  - On the choice of a picture's edge: option 3, rounded corners and a thin line. That is what the branch draws.
  - They asked which size Files uses: regular, but Files sets rows of 26 pt where regular is 24. Asked back whether Files should go to 24, their choice for tables in T029.
  - Next: main is merged into the branch, then the checks.
- 2026-12-26T08:42Z What the rounds settled is one change on today's main: kit/t642-look, 89f553342. The branch of the preview stays as it is.
  - Looked at off screen in light and dark: pictures in rows, the selection that follows the focus, and a name edited in its row, which was not there during the rounds and is now drawn in the accent too.
  - Found by reading: when an edit ends, the table may draw its selected row gray for a frame before the focus is back. The gray look hid that. New checks read the row's color in every frame drawn; a hosted job now shows whether it happens.
- 2026-12-26T08:44Z The owner, 2026-12-26T08:43Z, on the height of Files' rows: "Yes, let's move to the standard 24. Ship it."
  - The line is in the Files app (rowHeight in filesTable.tsx), so it goes to the apps coordinator. The sample of Files' table in the canvas follows it here.
- 2026-12-26T09:13Z The first hosted job on the settled look (gh-51923375096, on 89f553342) found one real fault and several checks that still held the old look.
  - The fault: when an edit ended, or a press took it to another row, the selection was gray for a frame before it was the accent again. The table counted itself without the focus between the field and itself. It now listens to the focus within it.
  - The checks: a picture's colors on screen (its thin line lies over the outer pixels), the ring's evenness on a row in the accent (the ring is the row's own color there), and three of the prototypes, which took a table's own look for the gray.
  - All in bb9b1ed05; job gh-51926633475 runs the same parts again.
- 2026-12-26T09:49Z Job gh-51926633475 on bb9b1ed05 (arm64): 1346 checks pass and 1 fails; the pictures' checks 1191 pass, none fails. With the picture's edge taken out of the source, its three new checks fail, as they should.
  - The one that fails: pressing another row while a name is edited still drew one gray frame. A press focuses what takes keys, and the table took none during an edit, so nothing had the focus until our own call a moment later.
  - Repaired in b67522d28: the table goes on naming one key, Escape, which the field takes first. Main is merged in (f61be699a); the types and the 190 plain tests of the components package pass. The next job runs the edit's check three times, with the tables and Files.
- 2026-12-26T10:13Z Ready for the full run: kit/t642-look at f61be699a, with main of today merged in.
  - Job gh-51930499513 on that head (arm64): 1135 checks pass, none fails: the edit's check three times, the tables and lists, the prototypes with Files. The row keeps its color in every frame as an edit ends and as another row is pressed.
  - The pictures' checks (1191 pass) and the settled scenes ran on bb9b1ed05, before the last change to the table's keys and the merge. x86_64 and macOS: only in the full run.
- 2026-12-26T11:53Z On main as da943d46f. Apps has the API and that revision for T524, by message and in T524's log.
  - Still open in Files, not here: the row height of 24 the owner asked for (rowHeight in filesTable.tsx).
- 2026-12-26T11:54Z checked: Tell Apps the supported API and revision to use for T524.
- 2026-12-26T12:35Z done

## Result

On main in da943d46f: 24-point rows, small pictures with a rounded corner and a thin line of their own shape, and a selection in the accent only where the keyboard is; main's runs 51943043124 (kit) and 51943045957 with 51945192492 (desktop) read job by job, and what was red in the kit run has its own tasks (T1633, T1640, T1641).
- Files sets its own row height until its next change; the apps' coordinator does that.
- An app's icon in a row without that line is with T772.
