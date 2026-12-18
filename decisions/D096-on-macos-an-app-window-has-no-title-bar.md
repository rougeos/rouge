---
id: D96
title: On macOS an app's window has no title bar, and the system's window buttons sit where our own are drawn
status: decided
date: 2026-12-18
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
specs:
  - specs/13-app-framework.md
---

# D96: On macOS an app's window has no title bar, and the system's window buttons sit where our own are drawn

On macOS, a window of an app built on the framework is opened without the system's title bar: the app's content fills the window and the app draws its own bar at the top. The system's three window buttons are kept, and are placed where the framework's window frame draws its own on our desktop, so that an app's toolbar and sidebar line up with them the same way on both.

**Status:** decided on 2026-12-18 by the owner. Built the same day for the Tasks app; the canvas app still has a title bar.

## Context

The framework's window frame (the component an app's window is made of) draws a bar that holds the three window controls at its start and, in the unified layout, the app's toolbar on the same line; sidebars and panels are placed against those controls. On our own desktop that frame is the window. On macOS an app's window was an ordinary titled window: the system's title bar sat above the content, so the app's own bar started below it, the window had two bars, and nothing in the app lined up with the system's buttons. The Tasks app, which the owner uses every day on macOS, showed it most.

## Options considered

- **The titled window, as it was.** Nothing to build; two bars and no alignment.
- **No title bar, the system's buttons placed where ours are drawn** (chosen). The content fills the window under a transparent title bar with no title; the app's bar moves the window; the system's buttons are moved to the place of the drawn ones.
- **No title bar and our own drawn buttons on macOS too.** Not asked for and not pursued: the system's buttons bring the system's behaviour (the zoom button's menu, full screen, the look in an inactive window) with them.

## Why this option

The owner, 2026-12-18: "On macOS, let's adopt the style without titlebar, and position the traffic lights at the same location that we do in kit so that the alignment works for the task app."

## How it works

- An app asks for it when it starts (`titleBar: "hidden"` in the launcher; in Rust, the window's `title_bar`, `TitleBar::Hidden`). The default stays the platform's title bar.
- An element of the app is marked as moving the window (`movesWindow`): pressing and dragging it moves the window as a title bar does, the controls and fields inside it keep their presses, and a double press does what the system does on a title bar.
- An element of the app says where the window's own controls go (`windowControls`: the first one's start edge and their center line). It is as wide as they are, and takes no room when the window has none over its content (full screen, a platform's own title bar).
- The window frame component does both for an app (`isAppWindow`): it fills the window, draws no edge, shadow or controls of its own, and leaves the system's buttons their room in its bar, for every toolbar size.
- Nothing in these names is specific to macOS or to the renderer. On Linux the request changes nothing for now: there, our compositor will draw the frame of a window that asks for it, or the app's own frame is the window (D93).

## Costs and consequences accepted

- The system's buttons are the system's size and spacing, not ours: they are placed on our line and start edge, and the room the bar leaves them follows their real width.
- Where the buttons sit is read from the system at run time, because the renderer's built-in numbers did not match the macOS version tested (27).
- An app that hides its title bar must draw a bar that moves the window, or the window cannot be moved by the pointer. The window frame component does; an app that does not use it has to mark an element itself.
- The canvas app keeps its title bar until it is given a bar of its own.

## Links

- [specs/13-app-framework.md](../specs/13-app-framework.md), section 4.
- `kit/docs/protocol.md`, "The window's title bar": the request, the two element properties and what the inspect interface reports.
- [D93](D093-server-side-window-frames-and-no-stuck-windows.md): who draws a window's frame on our own desktop.
- [D63](D063-the-classic-macos-guidelines-are-the-ux-reference.md): behaviour follows the classic macOS guidelines.
- Task T175.
