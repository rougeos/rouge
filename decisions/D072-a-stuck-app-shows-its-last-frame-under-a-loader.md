---
id: D72
title: A window whose app is not answering shows its last frame under a loader
status: decided
date: 2026-12-15
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
specs:
  - specs/13-app-framework.md
  - specs/02-desktop-environment.md
---

# D72: A window whose app is not answering shows its last frame under a loader

When an app stops answering, its window keeps showing the last frame it drew, with a loader over it, and takes no input until the app answers again. It never shows empty or half-built content as if it were live.

**Status:** decided on 2026-12-15 by the owner. Answers the stuck-script part of Q85. The framework's part (the watchdog, and the loader in the worker layout) was built on 2026-12-16; the compositor's part, which is what shows the loader when the interface thread itself is stuck, is designed and not built.

## Context

With consistency before responsiveness (D70) and the app's JavaScript on the interface thread (D71), a slow or stuck script stops the window from drawing. The first list that waited for its rows had a one-second watchdog after which it showed empty slots and logged a line. The question put to the owner was whether to wait without limit or to show an explicit busy state after about a second.

## The decision, in the owner's words

> "Let's have a busy state for the whole window, like on macOS. Actually, no, not like on macOS, but like on macOS, when you restart the system and it tries to reopen Windows, it shows a snapshot of the previous window with a loader on top, so we can do something like that."

## Options considered

- **Wait without limit,** showing the last frame with nothing over it. The window looks alive and does not react.
- **Show what is ready,** with empty slots or stale parts. Rejected by D70.
- **A busy state for the whole window (chosen):** the last frame, as a picture, under a loader.

## Why

The owner's choice, modelled on how macOS shows a window it is reopening after a restart. No further reason was given. It keeps D70: what is on screen is either the app's real state or plainly marked as not live.

## Costs and accepted consequences

- When the interface thread itself is stuck, it cannot draw the loader. Something else has to: on our OS the compositor, which holds the window's last buffer and can tell that an app has stopped answering by a ping, as window managers do; on macOS a second thread in the app's process, if the renderer allows presenting from one, beside the system's own busy cursor. The compositor's part is a requirement on the shell (spec 02).
- The delay before the busy state appears, what the loader looks like, and whether the frame is dimmed are not decided.
- The list's one-second watchdog with empty slots is replaced by this.

## Supersedes and superseded by

Nothing. Applies D70; follows D71.

## Where the detail lives

[specs/13-app-framework.md](../specs/13-app-framework.md) section 4.
