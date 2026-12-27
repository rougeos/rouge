---
id: T1944
title: Kit: a style key nobody knows is said, and where a scroll area keeps its place
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-27
updated: 2026-12-27T08:33Z
---

## Goal

Two things cost time while the PDF pages of Quick Look were built (T102).

- An inline style key that the framework does not know (top, inset) is ignored without a word. In development it should be named in the log.
- A scroll area keeps its place by its testID. New content under the same one starts where the old was left. initialScroll="start" is the way out, and no page says so.

## Done when

- [ ] In development a style key the framework does not know is named once in the log, with the element
- [ ] The documents say that a scroll area's place is kept by its testID, and how a new content starts at the top

## Log

- 2026-12-27T08:33Z started
