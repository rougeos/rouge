---
id: T2816
title: Share Peek’s PDF thumbnails and page navigation with Preview
status: in-progress
owner: Kit agent (shared pages)
area: kit
created: 2026-12-30
updated: 2026-12-30T23:13Z
parent: T643
---

## Goal

Preview needs the same optional page thumbnails and continuous scrolling as Peek (T102). The owner asked for this in T643 on December 30. Keep Page Up, Page Down and the current page indicator. Keep the approved pinch and pan behavior of ZoomView.

With a wide first page and a tall second one, fit the page width without shrinking the whole document to fit. Let the caller move to the start of a page at the current zoom when a thumbnail or shortcut is used. Today ZoomView only takes an opening position and can fit only the whole column.

## Done when

- [ ] Expose one page thumbnail control and the page layout code from T102 to both callers. Show the selected page as the reader scrolls.
- [ ] A document can fit to width and move to a chosen page at the current zoom, without reopening the view or losing the pinch position.
- [ ] Check mixed page sizes, keyboard navigation and a sidebar opened midway through a document with both callers.

## Log

- 2026-12-30T22:37Z assigned: Kit agent (shared pages)
- 2026-12-30T22:37Z started
- 2026-12-30T22:37Z An agent has it, on kit/t2816-pages. Proposed interface, sent to Apps:
  - ZoomView gets a third zoom beside fit and a number, the content's width, and a call that moves to a point of the content at the present zoom
  - the thumbnails, their sizes and the reckoning of the page in view leave Quick Look's own files and take plain values (count, shapes, pictures, page), with no word of Quick Look in them
  - the app keeps the reading of the document, the keys and whether the sidebar is open
- 2026-12-30T22:38Z Read the task, T102's pages branch and the zoom code. Plan: A) ZoomView's fit-width, moveTo and onMoved; B) merge T102's pages (a66738525d) into kit/t2816-pages so that their branch joins cleanly later, then split out PageThumbnails and one layout function.
- 2026-12-30T22:39Z Apps accepted the interface with four additions: thumbnails as ImageSource; an unknown shape taken from page one, and no movement in view when it arrives; onMoved tells the same bounds as visible; fit-width keeps the top of the view when the width changes. Taking all four; for the second, ZoomView gets the places where its pages begin, so the hold is done in the view itself, also during a glide.
- 2026-12-30T22:42Z The owner approved Preview's design; a third piece follows A and B: the page reader of Quick Look (order, memory limit, letting go, canceling) made shared, taking what to read and the scale from its caller. A and B are handed in first.
- 2026-12-30T22:42Z The owner approved Preview's design (T643, iteration 12): the thumbnails, no margin, scrolling, no arrow buttons, shortcuts kept. That is for Preview; Quick Look's own design is still asked in T102.
  - The reader of the pages is shared as well, so that there are not two. Order: zoom and thumbnails first, then the reader.
- 2026-12-30T22:45Z Part A written and pushed (f53d4566c1): fit-width, moveTo, onMoved and parts on ZoomView; tsc clean. Checks running on hosted runners: gh-52855760787 (arm64, zoom parts and quick-look), gh-52855775344 (x86_64), gh-52855792006 (core tests and interface list).
- 2026-12-30T22:58Z A and B1 pushed on kit/t2816-pages: ZoomView (fit-width, moveTo, onMoved, parts) in f53d4566c1, PageThumbnails and pageLayout in 3a29d68358. These two hold no Quick Look change, so Apps can start from 3a29d68358 plus bf041c72ac and 9d53aafad2 (core test fixes).
  - Zoom behaviour check and the old zoom-jump, zoom-pixels and quick-look parts passed on hosted arm64 at f53d4566c1 (gh-52855760787).
  - Then c4add711d0 merges Quick Look's page round (a66738525d, not on main, its design still with the owner), 1d26c12b5f moves it to the shared pieces, b66adf4186 is piece C (useDocumentPages). Node tests 345 pass, core tests 509 pass (gh-52856941672).
  - Running now at cf15a68f4b: behaviour on arm64 gh-52857643109, x86_64 gh-52857654980, and the run without the top-keeping that must fail, gh-52857667332.
- 2026-12-30T23:10Z Apps starts Preview (T643) on the shared pieces, locally. The reader's commit sits on Quick Look's page round (T102), which the owner has not approved: if T102 is still open when Preview is ready to land, a join without the Quick Look change is made for it.
- 2026-12-30T23:12Z Preview needs to keep the document version it opened. The shared reader at b66adf4186 adopts a changed file after a read. Preview already checks the device, inode, size and modification and change times.
  - Please allow a caller to pin those facts at open and fail the document if they differ on the first or any later read. Keep Quick Look’s current default separate.
  - A second concern is decoding page one twice. Preview reads it to set the opening size. Can the reader accept that first picture with clear ownership?
- 2026-12-30T23:13Z Page one read twice (T643): left as it is and measured by Apps first. Preview does not know the kind of file before its first read, so the PDF reader cannot stand above its window. A hand-off is made only if the cost can be seen.
- 2026-12-30T23:13Z The reader can keep to the version the caller opened: 3669634981 on kit/t2816-pages.
  - useDocumentPages(source, inView, thumbnailsInView, { largestPage, zoom? }), source = { id, open(signal) => Promise<OpenFile>, expected? }.
  - expected is what fstat with bigint gives (dev, ino, size, mtimeNs, ctimeNs). Compared at open and after every read, thumbnails too. A difference gives failure "changed" (new in DocumentPageFailure), lets every page go and stops; only another id starts again. A rename counts as a change. Left out, a changed file is read again, as before.
  - Called above a window with inView {first: 1, last: 1}, it reads page one first and gives count and shape.
  - Node tests 352 pass; the five new refusal tests fail with the comparison switched off.
