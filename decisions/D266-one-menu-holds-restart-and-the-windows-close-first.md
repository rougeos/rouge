---
id: D266
title: One menu at the bar's start holds Restart and Sign Out, and the windows close before a session ends
status: decided
date: 2026-12-28
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D210]
specs:
  - specs/02-desktop-environment.md
  - specs/34-session.md
---

# D266: One menu at the bar's start holds Restart and Sign Out, and the windows close before a session ends

The mark at the far left of the menu bar opens a menu with the commands for the computer: About This Computer and Settings, then Sleep, Restart and Shut Down, then Lock Screen and Sign Out. Control-Escape opens it from anywhere. Before a restart, a shutdown or a sign-out, the desktop closes every window as if the person had pressed its close button, so that each app can ask about unsaved work.

**Status:** decided by the owner on 2026-12-28, in task T2200. The menu, its key and its questions are drawn and can be tried in a preview. It is being built.

## Context

Nobody could restart, shut down or sign out from the desktop. The mark at the bar's start opened nothing.

[D210](D210-status-items-classic-plus-a-control-center.md) settled the items at the bar's end and left open whether these commands go in a menu at its start. The owner had asked for such a menu: "We'll need an equivalent of the Apple menu all the way to the left." And for a key, when the bar over full screen apps was discussed: "I agree we need a key. That key can also work outside of fullscreen mode, to maybe open the first menu to the left, so that left right up down keyboard nav is easy from there, and ESC closes the menu and restores focus where it was."

An app of ours keeps what it shows when it is ended. An app of another maker was simply ended, and what it had not saved was lost.

## The options

**The order of the menu.** It was first drawn as Lock Screen, Sleep, Restart, Shut Down, Sign Out. The owner chose the order of macOS instead.

**When it asks**

1. **Only when something is unfinished.** Chosen, and recommended. With nothing unfinished it acts at once.
2. Always before Restart and Shut Down.

**The key**

1. **Control-Escape.** Chosen, and recommended.
2. Control-F2, which macOS uses for the menu bar.
3. A tap on the Command (Windows) key alone, which people from Windows know from their Start menu.

## The owner's answers

> Let's match the macOS order (Lock Screen with sign out, Sleep with Restart/Shut down).

And to the menu in that order, the question and the key:

> Good. Ship it!

## Why

- The order follows macOS, as the owner asked, and as our design does elsewhere ([D63](D063-the-classic-macos-guidelines-are-the-ux-reference.md)).
- The windows are closed first because an app of another maker cannot tell the desktop that it has unsaved work. Asked to close, it asks its own question.
- Control-Escape opened the Start menu before there was a Windows key, it is on every keyboard, and nothing opens by accident.

The last two are the reasons the question gave. The owner accepted them and added none.

## What it costs, and what follows

- A restart can wait for an app that asks its person something. The bar then says which app it waits for, with Cancel and Restart Anyway.
- Cancel does not open again what has closed already.
- An app in the middle of something, such as copying files, can hold a restart. Wait lets the computer restart by itself once the app is done.
- With somebody else signed in, an administrator is asked ([D422](D422-a-restart-with-someone-else-signed-in.md)).
- Apps that use Control-Escape themselves no longer get it.
- A row whose window does not exist yet is left out of the menu until it does.

## Links

- [specs/02-desktop-environment.md](../specs/02-desktop-environment.md): the desktop
- [specs/34-session.md](../specs/34-session.md): the end of a session
