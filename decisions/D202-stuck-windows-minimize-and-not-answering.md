---
id: D202
title: Moving a stuck window, minimize before the dock, and what a window that is not answering looks like
status: decided
date: 2026-12-21
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D93]
specs:
  - specs/02-desktop-environment.md
  - desktop/compositor/docs/window-frames.md
---

# D202: Moving a stuck window, minimize before the dock, and a window that is not answering

**Decision.** There is no key chord for moving any window. A window is moved from its frame, from the drag region its app declared, from the dock and the window overview when they exist, and, when its app has stopped answering, by dragging anywhere in it (unless it is fullscreen). Minimize waits for the dock. A window whose app has stopped answering is darkened and shows a spinner.

## Context

D93 says that the compositor draws the frame of every app that accepts it, and that for the others there is a way to handle the window that does not depend on the app. The design (`desktop/compositor/docs/window-frames.md`, section 7) put three choices to the owner as question Q211: which keys move or resize any window by dragging anywhere in it; what minimize does until there is a dock; and how soon the desktop says that an app has stopped answering, and what closing its window then does.

The first choice was put with a mistake: the question said that holding Control and Command to drag a window is what macOS does. It is not; macOS has it only behind a hidden setting that is off by default. The owner asked ("I have never experienced this. Are you sure?"), and the question was corrected before the answer below.

## Options considered

1. Moving any window: (a) Control and Command held, with a drag anywhere; (b) Command alone, as other Linux desktops do with their Super key, at the cost of Command-click in apps; (c) no chord: only the dock and the window overview can move a stuck window.
2. Minimize before the dock: (a) the window rolls up to its title bar; (b) it hides and comes back from a menu; (c) no minimize until the dock. The coordinator recommended (c), because (a) and (b) would be built only to be removed.
3. Not answering: (a) said after 3 seconds, with the busy pointer and our own bar on the window, closing offers Force Quit; (b) the same after 5 seconds; (c) after 3 seconds, closing quits at once.

## The decision, in the owner's words

Owner, 2026-12-21, answering task T120:

> 1. Maybe we could remember the last "draggable area" that was marked by the app, and still allow that to move the window? Or does that never make its way to the OS? In any case, I think we should at least do C (let dock + window overview move the window), and maybe let stuck windows be moved anywhere in the window.
> 2. Let's wait for the dock to support it.
> 3. Let's have an overlay that darkens the window and a spinner, to indicate that the app is stuck. We can also let the user drag it in that case (unless it's full screen).

## How it is read (the coordinator's design, to be corrected by the owner if wrong)

- **The draggable area.** For apps on our framework it does reach the compositor: they declare their drag region through our shape protocol, and the compositor itself starts the move from a press there, so it works when the app has hung. This already exists. For other toolkits that draw their own frame it never reaches the compositor: the app asks for a move at each press, and a hung app asks for nothing. Those are covered by the next point.
- **A window that is not answering** can be dragged from anywhere in it. Not when it is fullscreen.
- **The dock and the window overview** will be able to move any window; they do not exist yet.
- **Minimize** does nothing until the dock exists. The coordinator's choice until then: the button is drawn disabled, not left looking live.
- **The look of not answering:** the window darkened, a spinner over it. The delay is 3 seconds, the coordinator's recommendation; the owner did not pick a number.
- **Not decided here:** how a stuck window that draws its own frame is closed (its own close button is dead). It goes to the owner with the Force Quit stage.
- **The Control-Command drag built in the first stage** is no longer a feature. It stays in the code, undocumented to users, only until there is another way to take a window out of fullscreen (the reserved way out that the fullscreen design calls for), because the rule that an app can never trap the user needs one; then it is removed.

## Why

The owner gave no reason beyond the words above. The coordinator's understanding, not the owner's statement: a chord nobody knows guarantees little, while a stuck window that visibly says so and can simply be dragged needs no knowledge.

## Costs and consequences accepted

- A window of another toolkit that draws its own frame and is answering can be moved only by its own frame, as on every other desktop.
- Until the dock exists there is no minimize at all.
- A hung window cannot be resized by a chord; resizing it waits for its app or for Force Quit.

## Links

- [D93](D093-server-side-window-frames-and-no-stuck-windows.md), which this refines; the guarantees [D84](D084-the-way-back-to-the-desktop-always-works.md) and [D86](D086-the-desktop-always-takes-priority.md).
- `desktop/compositor/docs/window-frames.md`, section 7; task T120.
