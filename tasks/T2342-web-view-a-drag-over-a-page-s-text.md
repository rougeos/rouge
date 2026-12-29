---
id: T2342
title: Web view: a drag over a page's text selects it
status: in-progress
owner: t2342-page-select
area: kit
created: 2026-12-28
updated: 2026-12-29T10:38Z
parent: T2054
---

## Goal

In a real web page a drag over plain text selects nothing, and a press on a link to a place in the same page is not followed when the page is a data: address.

Both were seen while T2239 was checked, on Linux and on macOS, in a window that was in front, with and without that change. So they are older faults of the web view.

For the link there is only a guess: the engine may refuse to go to a data: address from a page. It is to be tried with a page that a server gives.

## Done when

- [ ] A drag over text in a page selects it, and Copy takes it, on Linux and on macOS
- [ ] A link to a place in the same page is followed on a page from a server; what holds for a data: page is known and written down
- [ ] A check with the real engine that is seen red without the repair

## Log

- 2026-12-29T10:36Z assigned: t2342-page-select
- 2026-12-29T10:37Z started
- 2026-12-29T10:38Z Job gh-52502793859 started: a server page in the real engine, drag, Copy and in-page link, as built and with the press carrying its own held button.
