---
id: T205
title: Desktop: the lock screen with user selection, and animated backgrounds
status: queued
owner: kit coordinator
area: kit
created: 2026-12-18
updated: 2026-12-18T22:16Z
---

## Goal

The owner, 2026-12-18, adding to the explorations started the same day (notifications, the quick launcher, the app grid): "Also: - Lock screen, with user selection. I think I'd like something that in addition to user-selected wallpapers, also supports animated background. Let's try something in the style of the PS5 menu background for example." The screen shown when the machine is locked or nobody is signed in: who is on this machine (user selection), the field for the password or other secret, the clock, and what else belongs there; over a wallpaper the user chose, or over an animated background drawn by our renderer, in the manner of that console's menu background (slow drifting light and particles). Candidates in the canvas, for the owner to choose; nothing is built into a real session before that. Tracker Q65 (the sign-in screen, the lock screen and fast user switching) is the open question this serves.

## Done when

- [ ] A written comparison of how the main systems do the lock and sign-in screen (macOS, Windows 11, GNOME, KDE Plasma, iPadOS, ChromeOS, the game consoles), in kit/design, with what each gets right and wrong and what the candidates take from them
- [ ] Candidates in the canvas under Prototypes / Desktop with made-up users: one user, a few, many; the password field and its states (empty, typing, wrong, checking); the clock; a user's own wallpaper and at least two animated backgrounds drawn by our renderer, one in the manner the owner named; light and dark; what each animated background costs in frame time and how it stops when it should; one inbox question for the owner
- [ ] The chosen design built as a shell piece; what it needs from the base system (accounts, sign-in, accessibility before sign-in) listed for the OS coordinator
