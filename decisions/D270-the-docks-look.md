---
id: D270
title: "The look of the dock: roomy, able to hide by itself, with folders that open in a card"
status: decided
date: 2026-12-28
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D80]
specs:
  - specs/02-desktop-environment.md
---

# D270: The look of the dock: roomy, able to hide by itself, with folders that open in a card

The dock has 48 point icons with the same room on every side, and can hide by itself. A folder can be pinned in it: it opens as a card that is as wide as its files, or as a standard menu.

**Status:** decided by the owner on 2026-12-28, at the end of nine rounds of drawings in task T780. It is a prototype; the real dock is not built yet.

## Context

[D80](D080-a-global-menu-bar-and-a-dock.md) put a dock at the bottom of the screen and settled nothing of how it looks. On 2026-12-23 the owner added:

> Idea for the dock: ability to pin a folder like macOS. Important for quick access to downloads.

## What the owner said

On the first drawing:

> Give apps a little more space to breathe, also, make sure padding is same above and under.

> We need to support auto-hiding dock.

> I don't love that the tooltip changes on an app while opening, it visible as soon as the user clicks and looks glitchy. Keep it as the app name.

> Also, background should use transclucent material like windows.

> Minimizing works great. I might tweak the animation, but that's a separate work track.

On the second:

> The list view is good: using a standard menu is the right call.

> Bigger docker is better.

On the folder's card, in the last rounds:

> Let's go for "as wide as its files", with a min of two files fro the width.

> Ok. Let's do 2 item width as minimum, but with the single item centered (no need for the iconbutton).

And to end:

> We might need to tweak the progress bar that appears on the folder, but pass that info to the agent working on the folders icons. For the work here we're done. Ship it.

## What was decided

- **Room:** 12 points between icons and on every side, with icons of 48 points.
- **It can hide by itself,** and then comes when the pointer reaches the bottom edge.
- **Over an icon stands the app's name,** also while the app opens, is slow or has quit.
- **It is of the same translucent material as windows** ([D226](D226-one-material-for-chrome-and-popups.md)).
- **A folder's card** has the folder's name with the number of items under it, and a button "Open Folder". It is two to four files wide, a single file in the middle, and it scrolls.
- **A folder shown as a list** is a standard menu.

## Proposals that the owner saw and did not judge

These are in the approved drawing as the agent proposed them. The owner was told that they were kept and said nothing of them apart, or was not asked again.

- A dot under a running app.
- A second press on the app in front does nothing.
- A minimized window gets a small picture of its own at the end of the dock.
- The dock is always there until the person makes it hide.

## Options considered

- **Icons of 40 or 48 points.** 48.
- **A minimized window** as its own picture, or inside its app's icon.
- **The card as wide as four files always,** or as wide as its files. The second. For a single file, three ways: at the left, in the middle, or a card one file wide with an icon button.

## Why

The owner asked for more space, the same above and under. The name stays because the change "looks glitchy". No reason was given for the other points.

## What it costs

- A dock that is always there takes its height from a zoomed window.
- The card changes its width from folder to folder.

## Open

- The folder icons, and the progress bar of a download on them (T1907).
- Whether Downloads is pinned from the start, and whether a file dropped on a folder goes into it (T774).
- How a window travels when it is minimized (T1941).

## Links

- [02-desktop-environment.md](../specs/02-desktop-environment.md)
