---
id: D207
title: Notifications at the top end, kept in a column on the black, their controls shown on hover
status: decided
date: 2026-12-21
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: []
specs:
  - specs/02-desktop-environment.md
  - kit/design/notifications.md
---

# D207: Notifications at the top end, kept in a column on the black, their controls shown on hover

**Decision.** A notification's banner appears at the top end of the screen, under the menu bar's status items. Notifications are kept in a column at the screen's end, on the menu bar's own black, opened from the clock: the desktop's rounded area is cropped from its end edge to make room, and nothing in it moves. A notification's close control and its actions show only while the pointer is over it or the keyboard's focus is in it, and they are buttons, never a menu. Escape, or a press anywhere on the desktop, closes the column, and that press reaches no app.

## Context

The desktop needs notifications: banners that arrive while you work, and a place where they are kept. Task T203 compared how macOS, GNOME, Windows 11, KDE Plasma, iOS, iPadOS and Android do it (`kit/design/notifications.md`) and built candidates in the canvas, over the desktop prototype. While that question was open the owner described a second direction (task T225): on the desktop with the black menu bar and the rounded area under it, the controls and the notifications sit on the black at the screen's end, shown by cropping the rounded area from its end edge rather than by laying a panel over it. Both were built and put to the owner on 2026-12-20.

## Options considered

Where banners appear, and where notifications are kept (T203's question):

1. Top end, as macOS: banners under the status items, a side panel from the clock (the agent's pick).
2. Top end, with the month and today's events in the clock's panel.
3. Top middle, as GNOME: banners under the clock, a middle panel with a calendar.
4. Bottom end, as Windows.

How the place where they are kept looks (T225's question, the second direction):

1. As built: the area slides narrower, 360 pt, controls first, in cards that follow the appearance.
2. As built, but always dark on the black (no white cards in light mode).
3. As built, without the motion.
4. Prefer the earlier side panel over the desktop (T203).

The close control was proposed to show under the pointer and with the keyboard, with a switch showing it always instead; macOS shows a notice's several actions behind an "Options" menu.

## The decision, in the owner's words

Owner, 2026-12-21, answering T203 with its option 1:

> I like the "on black" option. All controls show only on hover, but without dropdown like the macos notifications (too much clicks). For the "on black" exploration, a few tweaks: The zone to the right should have an actual black background. No need to keep the controls and notifications in grey boxes. That will let us use more of the space. Also, let's design better quick controls for action center. Let's maybe take some inspiration from Android for that. Also: the open/exit animation doesn't feel good. I want a softer end for the curve of the movement, and I want the control under to be revealed with a zoom + fade in.

And answering T225 the same day:

> I gave feedback in a different task, you can move that feedback here. Escape and click anywhere on desktop closes: yes (doesn't give the click to an app). Better controls: feedback given in other task.

## How it is read (the coordinator's design, to be corrected by the owner if wrong)

- **Banners** at the top end under the status items: T203's option 1.
- **The place they are kept** is the column on black, not option 1's side panel over the desktop: "I like the "on black" option".
- **The column is the bar's own black** in both appearances, with no boxes around the controls or the notices; its content is always drawn in the dark treatment, as the bar is. Notices are told apart by space and type.
- **"All controls show only on hover"** is read as a notice's own controls, its close control and its actions, on banners and in the column; shown also while the keyboard's focus is in the notice, so they can be reached without a pointer. "Without dropdown": every action is its own button, one press does it. This is a named exception to the design's principle that nothing changes on hover (D62), which the owner had already called a principle and not an absolute rule for notifications ("No-hover is not a 100% rule. More of a general design principle. Notifications are not "normal" UI anyway.", 2026-12-18).
- **Closing:** Escape, or a press anywhere on the cropped desktop (the wallpaper, a window's visible part, the dock), closes the column, and the press is not given to any app or window.
- **The motion** of the edge and the reveal of the column's content by a zoom and a fade: proposed values in the design note, provisional until the system's standard curves exist (T291).

## Why

The owner gave a preference: "I like the "on black" option", and for the controls, that a menu is "too much clicks". No other reason was given; none is added here.

## Costs and consequences accepted

- A notice grows by a line of buttons while the pointer or the focus is on it, which moves the notices under it in the column.
- The framework gained two host props for it: `appearance`, to draw a part of a window in the other appearance (the column's dark content in a light window), and `onFocusWithin`, so a notice can tell that the focus is anywhere in it.
- A press on the desktop while the column is open does nothing but close the column, even on a window the person meant to use.

## Still open

- The column's width (320, 360 or 400 pt), controls or notifications first, the cropped edge's corners, whether the dock stays or re-centers, and whether banners sit in the area or in a black bay from the bar.
- Whether a notice in the column is read under its app's name or with its own tile.
- The quick controls at the top of the column, now the Control Center of D210: their layout and set.
- The motion's values, until T291 sets the standard curves.

## Links

- `kit/design/notifications.md`, sections 11, 13 and 14.
- The canvas, Prototypes / Desktop: "Desktop: notifications and controls on black (compare)" and its cases; "Desktop: notifications (compare)".
- Tasks T203 and T225. D210, the Control Center.
