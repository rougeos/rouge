---
id: T033
title: Choose: which list an app reaches for by default
status: done
owner: kit coordinator
area: kit
created: 2026-12-16
updated: 2026-12-17T21:41Z
parent: T023
---

## Goal

During a fling while the app is busy for 500 ms, the React list never shows a blank row but stalls about 350 ms; the template list keeps scrolling (longest gap 47 ms). (Q88)

**Where to look:** nothing to look at; the measurements are in `kit/docs/lists.md`.


## Choice

Which list does an app reach for by default? (Q88)

1. Keep both as equals and state the trade where they are chosen (today)
2. Plain rows default to the template list; the React list is for rows that need full components

Lean: 2

## Log

- 2026-12-16T23:33Z blocked: waiting for the owner's choice
- 2026-12-17T01:01Z choice: Which list does an app reach for by default? (Q88)
- 2026-12-17T21:41Z done

## Result

The owner (2026-12-17):
- keep both, and document the pros and cons so that an app reaches for one or the other depending on the situation (a simple dropdown: React rows; a list of emails: the template list);
- the template list may later gain rows of different heights.

Recorded as D81; the comparison table and when to reach for which are in kit/docs/lists.md, 'Choosing a list'.
