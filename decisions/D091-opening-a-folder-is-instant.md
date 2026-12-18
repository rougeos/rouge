---
id: D91
title: Opening a folder in the Files app is instant, from a cache kept current even when no window is open
status: decided
date: 2026-12-17
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
specs:
  - specs/16-files-app.md
---

# D91: Opening a folder in the Files app is instant, from a cache kept current even when no window is open

Opening a folder in the Files app is instant, as far as it can be made so: the contents of the folders a user is likely to open are loaded ahead of time and kept current by file watchers, and this goes on when no Files window is visible, so that opening a window is instant too.

**Status:** decided on 2026-12-17 by the owner, as a requirement for the future Files app. The heuristics, the budget and what keeps the cache are open (Q206).

## Context

A file manager usually reads a folder when it is opened, so a large or cold folder appears after a wait, and the first window after sign-in is the slowest. The owner wants the opposite, and named the means.

## Options considered

- **Read a folder when it is opened.** What file managers usually do.
- **Keep a cache of likely folders, loaded ahead and kept current** (chosen).

## Why this option

The owner, 2026-12-17: "As much as possible we should aim for instant load time when opening a folder. That will be done through heuristics to preload the content of folders, and register file watchers to update that cache while we maintain it. This should also be the case when no Files window are visible, so that opening a window is always INSTANT."

## Costs and consequences accepted

- Something runs with no Files window open, holds memory and watches folders. The owner, the same day, on whether the rule against apps running unseen (D85) bears on it: "The "nothing runs unseen" rule doesn't apply to our own system apps, especially the Files app, as its such a core part of the DE." So it needs no indicator. It still must never cost the desktop its priority (D86).
- The cache has a budget (memory, watches, wake-ups) and so a limit: "as much as possible" is the owner's wording. A folder outside it is read when opened, as today.

## Open

Q206: which folders are loaded ahead and by what heuristics, the budget, what is cached (names and attributes, icons, thumbnails), network and removable volumes, where the cache lives (the Files app kept running, or a service of the desktop that other parts such as open and save panels also use), and how "instant" is measured.

## Links

- [specs/16-files-app.md](../specs/16-files-app.md): the Files app.
- [D85](D085-no-app-runs-in-the-background-unseen.md), [D86](D086-the-desktop-always-takes-priority.md): the guarantees it must live within.
- Task T117.
