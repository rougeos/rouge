---
id: T1927
title: Desktop: an agent has a desktop of its own, and never disturbs the person's
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-27
updated: 2026-12-27T02:49Z
parent: T629
---

## Goal

An agent uses the person's apps without disturbing them: not their pointer, not the place of their keyboard, not their windows.

The owner, 2026-12-27 (T1613):

"We might also want to do it in a way where they can click around without moving the user's cursor, nor moving the user's input focus. Essentially letting the agent act in a way that's not disturbing as much as possible. Same for opening windows that take focus. We also want the agent to have their own virtual desktop, where they can open the user's app without messing with the user's windows and state."

"The user should only be able to see that agent's desktop when they go to the agent's app and zoom on it (we'll figure out the exact interaction later)."

"If they user asks them to act within an already opened window, OR we're in skydive mode (which will be a different kind of desktop anyway), then the agent acts on the user's windows (in a non-disruptive keyboard/mouse way)".

- It stands on the virtual desktops (T629) and on how agents use apps (T1613, the base system's).
- What an agent may do, and when the person is asked, is settled there and not here.

## Done when

- [ ] One page: how an agent's desktop is made, shown and ended, which windows may be on it, and how an agent's input reaches a window without the person's pointer, keyboard or focus
- [ ] The owner has seen how such a desktop is opened from the agent's app
- [ ] In the compositor's checks: a window on an agent's desktop never takes the keyboard, never shows on the person's desktops, and costs no frame while nobody looks
