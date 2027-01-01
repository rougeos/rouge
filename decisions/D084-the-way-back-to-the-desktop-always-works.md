---
id: D84
title: The way back to the desktop always works; no app can keep the user stuck
status: decided
date: 2026-12-17
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D173, D575]
specs:
  - specs/15-desktop-guarantees.md
  - specs/13-app-framework.md
---

# D84: The way back to the desktop always works; no app can keep the user stuck

There is one consistent action that always takes the user back to the desktop, whatever the app in front is doing. No app can take the whole screen, the pointer or the keyboard in a way that disables it, and an app that has stopped responding cannot block it.

**Status:** decided on 2026-12-17 by the owner. The action is Command-Escape or a swipe up on the touchpad ([D575](D575-command-escape-or-a-swipe-up-returns-to-the-desktop.md), 2026-12-31). Refined the same day (below): it is a principle of the operating system, held by the OS coordinator.

## Context

It came up while deciding how far an app may control the pointer (D83): apps legitimately hide the pointer, lock it to their window and take the whole screen (games, video, remote desktops), and on other desktops the same abilities let a misbehaving or frozen full-screen app leave the user with no visible way out. On Linux desktops the escapes that exist (switching to a text console, a key combination that an app can ask the compositor to stop handling) are not something a user can be expected to know, and some of them an app can disable.

## Options considered

- **Leave it to each app,** with the compositor's usual shortcuts, which an app may ask to inhibit. What other Linux desktops do.
- **A guarantee held by the compositor** (chosen): one action that the compositor handles before any app sees input, that no app can inhibit, and that works when the app is frozen.

## Why this option

The owner, 2026-12-17: "I want a consistent way that users can use to always go back to the desktop. An app should never be allowed to fully steal full screen and be unresponsive. In the same way that on the iPad the home gesture ALWAYS works, I want to guarantee to users that they can NEVER get stuck in an app."

## Costs and consequences accepted

- The action is reserved: no app can bind it, receive it, or ask the compositor to stop handling it, including apps that are allowed to take every other shortcut (a game, a remote desktop, a virtual machine).
- Every way an app can hold the user is released by it: full screen, a hidden pointer, a pointer locked or confined to a window, a keyboard grab.
- It must not depend on the app: the compositor answers it in its own process even when the app in front is not responding, and the compositor's own input handling must stay responsive for that.
- Remote desktops and virtual machines cannot pass this one action through to the far side; they need another way to send it.

## Refinement, 2026-12-17: a principle of the operating system, with the OS coordinator

The coordinator of the desktop recorded this among the desktop's guarantees, with a task in the app framework's area. The owner, the same day, first of [D88](D088-in-use-messages-name-the-responsible-app.md) ("I meant this more as an OS principle than a kit principle") and then of the guiding principles together: "Actually yeah, all of these are meant more for the OS coordinator."

So the principle, its open question and its design belong to the OS coordinator (task T114), who decides where it sits in the OS specs. The desktop's coordinator keeps what is built in the compositor, the shell and the app framework (task T107), following that design. Counting this record among "all of these" is the desktop coordinator's reading: it was given shortly before the list of principles, as the first of them.

## Open

Q99 was answered on 2026-12-31 by [D575](D575-command-escape-or-a-swipe-up-returns-to-the-desktop.md), but for a touch screen.

## Links

- [specs/15-desktop-guarantees.md](../specs/15-desktop-guarantees.md): the desktop's guarantees to the user.
- [specs/13-app-framework.md](../specs/13-app-framework.md): where the desktop's decisions made so far are held (the layout, D80; cursors, D83).
- [D83](D083-cursors-are-vector-drawings-the-compositor-draws.md): what an app may do with the pointer.
- Task T106 (the compositor's pointer path) and T107 (this guarantee).
