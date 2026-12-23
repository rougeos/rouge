---
id: T565
title: Framework: an app reopens its window at the size it kept
status: queued
owner: coordinator
area: kit
created: 2026-12-22
updated: 2026-12-23T08:04Z
---

## Goal

An app has no way today to open its window at a size it kept: every window opens at the size its package file names (T561). The rule for our apps is that working state, window sizes included, comes back from the database when the app is opened again (D501).

What is asked: a window's size is something an app can read when it changes and give when the window opens, so that it can keep it in its database and restore it. Where the window goes on the screen is not the app's to say on our desktop; whether the compositor puts a reopened window back where it was is its own question, named here and not answered.

## Done when

- [ ] An app can read its window's size as it changes, and open its window at a size it gives; the size from the package file is the first size only
- [ ] The same call works for a kept app's reopened window
- [ ] kit/docs/app-structure.md says how an app keeps and restores the size, with the template doing it; changes.md has the entry
- [ ] Whether the compositor restores a reopened window's place is put as a question, with what other systems do

## Log

- 2026-12-23T08:04Z From T668's design: the app is told of a window's size only when the person set it, by dragging an edge.
  - A window's first size, and a size the framework cut to the screen, are not reported. So a window nobody resized takes its size from its document again.
