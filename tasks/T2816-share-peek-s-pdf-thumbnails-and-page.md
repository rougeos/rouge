---
id: T2816
title: Share Peek’s PDF thumbnails and page navigation with Preview
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-30T22:37Z
parent: T643
---

## Goal

Preview needs the same optional page thumbnails and continuous scrolling as Peek (T102). The owner asked for this in T643 on December 30. Keep Page Up, Page Down and the current page indicator. Keep the approved pinch and pan behavior of ZoomView.

With a wide first page and a tall second one, fit the page width without shrinking the whole document to fit. Let the caller move to the start of a page at the current zoom when a thumbnail or shortcut is used. Today ZoomView only takes an opening position and can fit only the whole column.

## Done when

- [ ] Expose one page thumbnail control and the page layout code from T102 to both callers. Show the selected page as the reader scrolls.
- [ ] A document can fit to width and move to a chosen page at the current zoom, without reopening the view or losing the pinch position.
- [ ] Check mixed page sizes, keyboard navigation and a sidebar opened midway through a document with both callers.
