---
id: T565
title: Framework: an app reopens its window at the size it kept
status: queued
owner: coordinator
area: kit
created: 2026-12-22
updated: 2026-12-22T18:33Z
---

## Goal

An app has no way today to open its window at a size it kept: every window opens at the size its package file names (T561). The rule for our apps is that working state, window sizes included, comes back from the database when the app is opened again (D501).

What is asked: a window's size is something an app can read when it changes and give when the window opens, so that it can keep it in its database and restore it. Where the window goes on the screen is not the app's to say on our desktop; whether the compositor puts a reopened window back where it was is its own question, named here and not answered.

## Done when

- [ ] An app can read its window's size as it changes, and open its window at a size it gives; the size from the package file is the first size only
- [ ] The same call works for a kept app's reopened window
- [ ] kit/docs/app-structure.md says how an app keeps and restores the size, with the template doing it; changes.md has the entry
- [ ] Whether the compositor restores a reopened window's place is put as a question, with what other systems do
