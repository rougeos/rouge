---
id: D245
title: A window that is opened again is where it was, always where it can be reached
status: decided
date: 2026-12-26
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D242]
specs:
  - specs/00-vision.md
---

# D245: A window that is opened again is where it was, always where it can be reached

When a person closes a window and opens that app again, its window comes back at its place and size, on the same display. If that display is gone, it opens where it can be reached, and the old place is kept for the display's return. An app can ask for another place for a window.

**Status:** decided on 2026-12-26 by the owner, on task T423. Built for one display and for our own apps with one window; what is left is under "Open".

## Context

D242 says what comes back after a restart, with the apps that were open. It left one case open: a window that the person closed themselves, and whose app they open again later the same day. Such a window could count as a new one, which the desktop places as it places any new window.

## What was considered

1. **Always back where it was.** Chosen.
2. **Only after a restart;** otherwise like a new window.

## Why

The coordinator recommended the first: on a Mac, most windows come back where they were. The owner chose it with two conditions: "Unless the app explicitly requests a special positioning. But yes, always in a place where it can be reached, so that logic has to be display aware."

## What was decided

- **The place is the desktop's to keep.** An app gives its window a name and is told no position.
- **Display aware.** The desktop keeps which display the window was on and the room it had there. In a smaller or another room the window is fitted at the same proportion, whole inside it. That does not change the place that is kept, until the person moves the window.
- **An app can ask for something else.** A window of a moment, such as a file dialog or a preview, opens as a new one each time, and a dialog opens over its window.
- **A second window beside an open one is a new one,** unless its app gives it the name of one that was closed.

## What it costs

- The desktop keeps a record of windows that are closed: ids, names and numbers, no title and no path, 64 places for an app.
- Each app with several windows has to give its first window the name of the one closed last. Files does not do that yet (T1490).

## Open

- Several displays: a window that comes back when its display is connected again, and one that was maximized on one display and moved to another (T985, its fifth step).
- What more an app may ask for than "as a new one" and "over its window". It comes with the first app that needs it.

## Links

- Tasks T423, T1490, T985.
- For an app's author: [kit/docs/app-structure.md](../kit/docs/app-structure.md), "A window that is opened again is where it was".
- How it works: [desktop/compositor/README.md](../desktop/compositor/README.md) and [kit/docs/proposals/restoring-apps.md](../kit/docs/proposals/restoring-apps.md).
