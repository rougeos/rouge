---
id: T1927
title: Desktop: an agent has a desktop of its own, and never disturbs the person's
status: in-progress
owner: t1927-agents-desktop
area: kit
created: 2026-12-27
updated: 2026-12-27T09:33Z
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

## Log

- 2026-12-27T09:15Z assigned: t1927-agents-desktop
- 2026-12-27T09:16Z started
- 2026-12-27T09:20Z The plan of the page went to the Kit coordinator: what each of the ten points will say, a trial on a hosted runner, and the three questions I expect for the owner.
  - Read for it: the compositor's desktops, windows, tokens, frames, clipboard and globals, and the pages on several desktops, several people and captures.
  - Nothing is written yet; I prepare the trial's script meanwhile.
- 2026-12-27T09:21Z The Kit coordinator accepted the plan and the trial, with five additions: each case told suspended and not told, the wrong cases of the rule on who acted last, what ends a menu there, two questions for the owner instead of three, and what is left out of a picture.
- 2026-12-27T09:33Z The trial's first run told little: it looked for the app's answer too early. It waits now, and the second run also sends keys to one window's app alone.
  - One thing it did show: a second window that an app opens by itself, from a button pressed by name, comes with no usable token and opens on the person's desktop, behind the window they are in.
