---
id: T306
title: Framework: an app that throws at start-up shows a blank window and says nothing
status: queued
owner: unassigned
area: kit
created: 2026-12-21
updated: 2026-12-21T06:04Z
---

## Goal

Found on the first image's play set (T299, 2026-12-21): an app whose start-up throws shows a blank window and logs nothing.

The case: the demo app opened its database in its read-only install folder; an await at the top of its bundle rejected; the window stayed open and empty, and neither the app's output nor the journal had a line.

An app that fails to start must say so: one line on its error output with the error, a non-zero exit, and no window left open (or a window that says the app could not start, if one is already shown). The same for an error thrown while the first frame renders.

## Done when

- [ ] A check: a bundle that throws at start-up exits non-zero with one line naming the error, and leaves no window; seen failing first
- [ ] The same for an error in the first render
- [ ] Landed on main on a run the coordinator has read
