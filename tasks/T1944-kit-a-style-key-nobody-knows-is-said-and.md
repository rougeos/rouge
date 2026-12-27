---
id: T1944
title: Kit: a style key nobody knows is said, and where a scroll area keeps its place
status: done
owner: kit-coordinator
area: kit
created: 2026-12-27
updated: 2026-12-27T10:41Z
---

## Goal

Two things cost time while the PDF pages of Quick Look were built (T102).

- An inline style key that the framework does not know (top, inset) is ignored without a word. In development it should be named in the log.
- A scroll area keeps its place by its testID. New content under the same one starts where the old was left. initialScroll="start" is the way out, and no page says so.

## Done when

- [x] In development a style key the framework does not know is named once in the log, with the element
- [x] The documents say that a scroll area's place is kept by its testID, and how a new content starts at the top

## Log

- 2026-12-27T08:33Z started
- 2026-12-27T08:43Z Branch kit/t1944-style-key (b8287c9b7, ec1508df0). gh-52082273286: typecheck, react tests 222/222, warning named, 368 entries opened (PASS: 0 failed). gh-52082579961: template and virtual lists keep their place by testID too.
- 2026-12-27T08:43Z checked: In development a style key the framework does not know is named once in the log, with the element
- 2026-12-27T08:43Z checked: The documents say that a scroll area's place is kept by its testID, and how a new content starts at the top
- 2026-12-27T08:54Z Review points done: key lookup by sets (146a23404), ignored keys taken out of the two prototypes (b08b9e644); pictures unchanged and no key named over 368 entries (gh-52083246308, PASS: 0 failed).
- 2026-12-27T08:59Z Read whole, the pictures of 126 prototype entries are the same before and after. Joined into the fortieth joint branch.
- 2026-12-27T10:41Z done

## Result

In development a style key that the framework does not know is named once, with its element. The place of a scroll area and its testID are in the documents. On main in 0f3579fca with the fortieth version, the whole runs green on both processor types and on macOS (kit 52090782158, desktop 52090795296).
