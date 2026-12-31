---
id: D264
title: A row of icons switches between apps, and a second key between one app's windows
status: decided
date: 2026-12-28
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D63, D257]
specs:
  - specs/02-desktop-environment.md
---

# D264: A row of icons switches between apps, and a second key between one app's windows

Command-Tab goes between the open apps, shown as a row of large icons. Command with the key above Tab goes between the windows of the app in front. For a person who chose Control for shortcuts, Alt takes the place of Command in both, and they do the same.

**Status:** decided by the owner on 2026-12-28, in task T2208. It is drawn and can be tried in a preview. Nothing of it is built in the desktop yet.

## Context

Command-Tab did nothing on our desktop, and there is no dock yet, so a window that is wholly covered could hardly be reached.

Our design follows the Mac's guidelines ([D63](D063-the-classic-macos-guidelines-are-the-ux-reference.md)). There the key goes between apps. A person can also choose Control as the key for shortcuts, so that those who come from Windows find what they are used to ([D257](D257-command-or-control-for-shortcuts.md)). On Windows, Alt-Tab goes between single windows.

## The options

Two things were asked.

**The look:**

- **A: a row of large icons,** with the name of the chosen one below. This was recommended.
- **B: a list,** each app with the title of its front window.

**What Alt-Tab goes between, for a person who chose Control:**

- **Apps:** the same for everybody. A second window of the same app is on the key above Tab. This was recommended.
- **Single windows:** what a hand from Windows expects. Every window is one step further, and in look A two windows of one app show the same icon until each is reached.

## The owner's answer

> A, and Alt-Tab goes between apps; Let's also support a CMD+` for between windows of the same app, and a matching shortcut on the windows side.

## Why

- **One behavior for everybody,** whichever key for shortcuts they chose, was the reason given with the recommendation. The owner chose it and gave no further reason.
- **The second key** is what makes a second window of an app reachable, since the first goes to apps only.

## What it costs, and what follows

- **A person from Windows presses another key** for the second window of an app than they are used to.
- **The keys are the desktop's own.** No app receives them, also not one that fills the screen or has stopped answering.
- **A quick tap shows nothing** and goes back to the app used before. The row comes when the key is held for a moment, whole, with no movement.

## What stays open

- What happens with minimized windows. It is settled together with minimizing (T780, T1941).
- Quitting or hiding an app from the row.

## Where the detail lives

- `kit/docs/proposals/switching-windows.md`: what other systems do, each case, and how it is to be built. It comes to the main branch with the first piece.
- [command-key.md](../kit/docs/proposals/command-key.md): the key for shortcuts
