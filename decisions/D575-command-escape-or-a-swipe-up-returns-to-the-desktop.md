---
id: D575
title: Command-Escape, or a swipe up on the touchpad, always returns to the desktop
status: decided
date: 2026-12-31
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D84]
specs:
  - specs/15-desktop-guarantees.md
  - specs/13-app-framework.md
---

# D575: Command-Escape, or a swipe up, always returns to the desktop

The action that always takes a person back to the desktop is Command-Escape on a keyboard, and a swipe up with three or four fingers on a touchpad. No app can receive, use or block either of them.

**Status:** decided on 2026-12-31 by the owner. Not built yet (task T107).

## Context

[D84](D084-the-way-back-to-the-desktop-always-works.md) promises that nobody is ever stuck in an app, also when it fills the screen, holds the pointer or has stopped answering. It left open which action that is.

What happens is the same whatever the action:

- The app in front leaves full screen and lets go of the pointer and the keyboard.
- The windows slide away, and the wallpaper, the menu bar and the dock are seen.
- The same action again brings the windows back. Nothing is closed.

On a keyboard without a Command key, it is the key in its place, with the Windows sign on most.

## Options

1. **A short tap of the Command key alone, or the swipe.** The coordinator's recommendation, since people find it by trying. Games that use that key alone would lose it, and it can happen by accident.
2. **Command-Escape, or the swipe (chosen).** It does not happen by accident, and takes no single key from games.
3. **Only the swipe, and a key that the owner names.**

The owner chose the second and gave no reason beyond what the options say.

## What it costs

- A person has to have learned Command-Escape once. The system has to show it where it is needed; how is open.
- An app that uses Command-Escape for something of its own never gets it. That includes games, remote desktops and virtual machines, which need another way to send it to the other side.
- The swipe up with three or four fingers is taken. An overview of all windows, if there is to be one, needs another gesture or has to be part of this one.

## Open

- The action on a touch screen.
- How a person learns of it, for example when an app first fills the screen.

## Links

- [15-desktop-guarantees.md](../specs/15-desktop-guarantees.md). Tasks T107 and T114.
