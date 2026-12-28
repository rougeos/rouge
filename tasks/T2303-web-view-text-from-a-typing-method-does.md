---
id: T2303
title: Web view: text from a typing method does not reach a page's field
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-28
updated: 2026-12-28T05:57Z
---

## Goal

Text put together by a typing method (an accent, Chinese, Korean) never reaches a field of a web page. It was seen on Linux, in the web view's own trial program, at every screen scale (T1688). No place for the caret is told either, so a typing method's list would not know where to stand.

Whether an app's page is hit in the same way, and whether macOS is, is not known yet.

## Done when

- [ ] It is shown where the text is lost, on Linux and on macOS
- [ ] Text from a typing method arrives in a page's field, and the page tells where its caret is
- [ ] A check types it that way into a page and was seen red without the repair
