---
id: T549
title: Scroll views: a position that can be saved and given back
status: queued
owner: coordinator
area: kit
created: 2026-12-22
updated: 2026-12-22T17:02Z
---

## Goal

Found in the header navigation round (T545, 2026-12-22): a plain scroll view cannot be put back at an offset. initialScroll takes the start, the end or a row of a template list.

So Back cannot return a page to where it was scrolled, and a window cannot reopen with its scroll position (D501, reopening with work intact).

Wanted: a scroll view's position can be read as a value an app keeps, and given back when the view is built, with no visible jump on its first frame.

## Done when

- [ ] A scroll view built with a saved position shows it on its first frame, with a check
- [ ] kit/docs/changes.md says what an app's author gets
