---
id: T107
title: Compositor: the action that always returns to the desktop (D84)
status: queued
owner: kit coordinator
area: kit
created: 2026-12-18
updated: 2026-12-18T00:17Z
---

## Goal

D84 (owner, 2026-12-17): "I want a consistent way that users can use to always go back to the desktop. An app should never be allowed to fully steal full screen and be unresponsive. In the same way that on the iPad the home gesture ALWAYS works, I want to guarantee to users that they can NEVER get stuck in an app." The compositor handles one reserved action before any app sees input; no app can bind, receive or inhibit it; it releases full screen, a hidden or locked pointer and a keyboard grab; it works when the app in front is frozen. First a proposal for what the action is (Q99), from what other systems reserve and what games, remote desktops and virtual machines need. For when the shell's compositor is built (D66); the proposal can come earlier.

## Done when

- [ ] A proposal for the action on a keyboard, a touchpad and a touch screen, and what it shows, put to the owner (Q99).
- [ ] In the compositor: the action works over a full-screen app with the pointer locked and hidden and the keyboard grabbed, and over an app that has stopped responding; a check holds each case.
- [ ] Checked by the coordinator and on main.
