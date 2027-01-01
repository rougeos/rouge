---
id: D485
title: An app that stays running without a window quits, and looks closed, like any other app
status: decided
date: 2026-12-29
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D225]
specs:
  - kit/docs/app-structure.md
  - specs/open-questions.md
---

# D485: An app with no window is not shown as running

An app that stays running without a window, which today is Files, behaves for the person like every other app. Quit closes its windows. With no window open, the desktop does not show it as running.

**Status:** decided on 2026-12-29 by the owner, in task T2754, after using the desktop on the first laptop. It refines point 6 of D225. Built with it; not yet tried on an installed system when this was written.

## Context

D225 lets Files keep its process when its last window closes, so that the next window opens at once. Its point 6 said: "Files has no Quit; closing its windows is enough." So Command-Q did nothing in Files, and the dock kept a dot under its icon while no window was open.

## What was decided

The owner, of Files: "We shouldn't reproduce the weird macOS behavior. Even if technically the app will never close, it should behave like a regular app: CMD+Q closes all closable windows, and app icon doesn't show dot when no windows are open."

1. **Quit closes the windows.** Command-Q, Quit under the app's name and Quit in the dock's menu close every window that can be closed, each as at its own close. The process stays, ready for the next one.
2. **With no window it looks closed.** No dot in the dock, and it is not in the app switcher. A press on its icon opens a window at once.
3. **A fault is still shown:** when the app is slow to open, does not answer or has failed.

This holds for every app that declares that it runs without a window (`kit.runsWithoutWindow`), not for Files by name.

## The options

1. As D225 had it: no Quit, and a dot for as long as the process runs.
2. **Like a regular app, with the process kept out of sight** (chosen).

## Why

A person thinks in windows. That the process stays is our means to open the next window quickly, and nothing they should have to know about.

## What it costs

- The app's memory stays in use after a Quit.
- Task Manager lists the process still, and can force it to quit. There the two views differ. It should say that the app stays ready in the background; that is not built.
