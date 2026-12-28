---
id: T2303
title: Web view: text from a typing method does not reach a page's field
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-28
updated: 2026-12-28T08:45Z
---

## Goal

Text put together by a typing method (an accent, Chinese, Korean) never reaches a field of a web page. It was seen on Linux, in the web view's own trial program, at every screen scale (T1688). No place for the caret is told either, so a typing method's list would not know where to stand.

Whether an app's page is hit in the same way, and whether macOS is, is not known yet.

## Done when

- [ ] It is shown where the text is lost, on Linux and on macOS
- [ ] Text from a typing method arrives in a page's field, and the page tells where its caret is
- [ ] A check types it that way into a page and was seen red without the repair

## Log

- 2026-12-28T08:45Z Where the text is lost: in two places, one after the other.
  - 1. The engine's program gives the Embedded Framework composed and committed text without a range, and the framework does nothing with it. Seen on Linux in the trial program; the repair and its check are on kit/t2303-page-text (head 63ea5b288). The check, web-probe states, is red without the range (gh-52254856132) and green with it on Linux and on macOS (gh-52258013341), both on the branch of T2054.
  - 2. The app's surface element sends a page keys only: neither text while it is made nor text that is kept. Read in crates/backend-rune/src/surface.rs, not seen in a running app. So a page in an app is hit in the same way, on both systems, until this half is there too.
  - What is left:
  - the app's half (2);
  - that the page's caret is told while a text is made, so that the list of words stands beside it (looked at in the run of this branch, gh-52259440972);
  - the line under a text while it is made: the engine is told of none today;
  - a word taken back, to be written again, which nothing on the way knows yet.
