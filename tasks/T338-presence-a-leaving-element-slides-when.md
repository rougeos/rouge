---
id: T338
title: Presence: a leaving element slides when its parent lays out again during its fade
status: queued
owner: unassigned
area: kit
created: 2026-12-21
updated: 2026-12-22T04:58Z
---

## Goal

Seen in the lock screen's round (2026-12-21): an element that leaves with a fade is drawn where it stood inside its parent. If the parent lays out again because of that removal (a row as wide as its content, centered in a column, shrinks and centers again), the leaving element slides with it while it fades. The owner saw 'Signed in' slide to the right as it faded; the round worked around it by making the row full width.

A leaving element stays where it was on screen while it fades, whatever its parent does. CrossFade with an instant resize in a centered parent may show the same.

## Done when

- [ ] Reproduced in a small entry: a centered row losing a child that fades out; and CrossFade with resize instant in a centered parent
- [ ] The cause and the fix (in the framework's presence handling, or a renderer change through the fork), with a behaviour check that reads the leaving element's place over the frames of its fade
- [ ] The lock screen's workaround removed if the fix makes it unneeded

## Log

- 2026-12-22T04:58Z assigned: unassigned
