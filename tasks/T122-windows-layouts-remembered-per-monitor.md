---
id: T122
title: Windows: layouts remembered per monitor, never off screen, snapping, a tiling mode (D172)
status: in-progress
owner: t1528-wallpaper
area: kit
created: 2026-12-18
updated: 2026-12-29T02:19Z
---

## Goal

For the longer term, not for now.

The owner, 2026-12-18: "For the DE: we should have very robust systems to remember window layouts per monitor and avoid user frustration.

We will write core principles and then build software based on that.

We should also make sure that a window can never fully be off screen, and also offer some snapping to make it easy to position windows. We will also offer a tiling mode." (D172).

The owner, 2026-12-23, on a layout for each workspace and one key to switch (T607): "We already planned on having tilling mode. So yes to quick switching between modes. Add to the spec for tilling/multi desktop."

The order the owner gives: core principles first, written down, then the software built on them. The open points are Q167.

What exists, on one screen:
- a moved window keeps 40 points within reach;
- a dragged window resists a little at the screen's edges and where it lines up with another window (T451, in progress);
- windows go back to their places after a change of scale (T361, in progress).

What is missing:
- the written principles;
- layouts remembered per monitor;
- snapping: which kind is open (Q167);
- a tiling mode with a quick switch. How it goes with several desktops is decided with T629.

Beside it: an app's window that comes back after a relaunch (T423), and the user's apps and windows after a restart (T426).

## Done when

- [ ] The core principles of window placement written and agreed with the owner, before any of it is built
- [ ] Layouts are remembered per monitor and per set of monitors: unplug and plug back, sleep and wake, a monitor that comes back on another port, and every window returns to where it was;
  - shown in tests that try to break it
- [ ] No sequence of events leaves a window fully off screen
- [ ] Snapping, and a tiling mode with a quick way to switch to it and back

## Log

- 2026-12-18T01:44Z assigned: kit coordinator
- 2026-12-18T01:44Z Taken by the kit coordinator. Queued with the other compositor work (T106 to T111, T120): it starts when the shell's compositor is built (D66), and its requirements go into that design from the start.
- 2026-12-23T11:01Z The owner, 2026-12-23, answering the review of Omarchy (T607), on a layout for each workspace and one key to switch: "We already planned on having tilling mode. So yes to quick switching between modes. Add to the spec for tilling/multi desktop." So the design has a quick way to change a desktop between floating and tiling, and says how it goes with several desktops (T629). Written into Q167 and the vision.
- 2026-12-23T19:35Z reworded the goal; it was:
  - For the longer term, not for now.
  - The owner, 2026-12-18: "For the DE: we should have very robust systems to remember window layouts per monitor and avoid user frustration.
  - We will write core principles and then build software based on that.
  - We should also make sure that a window can never fully be off screen, and also offer some snapping to make it easy to position windows. We will also offer a tiling mode." (D172).
  - The order the owner gives: core principles first, written down, then the software built on them.
  - Four things named:
  - window layouts remembered per monitor;
  - a window is never fully off screen;
  - snapping;
  - a tiling mode.
  - Open points are Q167. Created by the OS coordinator from the owner's message; the kit coordinator owns it.
- 2026-12-23T19:35Z reworded item 4 of 'Done when'; it was: Snapping, and a tiling mode
- 2026-12-29T01:44Z assigned: t1528-wallpaper
- 2026-12-29T01:44Z Two parts begin now; neither builds what the owner has not agreed to.
  - A trial of today's placement with random sequences: screens that come, go, turn or change their scale, windows moved, minimized, on other desktops, in full screen, a sleep and a wake. It looks for a window that is fully off every screen, or whose bar cannot be reached. What it finds is repaired.
  - The core principles of window placement as a draft of one or two pages, with a recommendation for the open points (Q167), for the owner to agree or change.
- 2026-12-29T01:45Z started
- 2026-12-29T01:52Z Part 1 is written: test/steps/placement.py goes through random sequences, the same for a seed, of screens, windows, the dock and the lock, and asks after each event that every window is on a desktop with 40 points of its top to press. A sequence that fails is made shorter and printed. Its first run on a hosted runner finds what it finds; the repairs come one at a time. The draft of the principles is written meanwhile.
- 2026-12-29T02:19Z The trial finds real faults (60 sequences, 14 red, in run gh-52429629054). Each ends with a window whose top cannot be pressed.
  - A person drags a window's top edge up under the menu bar, or down behind the dock.
  - One that hangs over a side has its other edge pushed to that side, or its app makes it smaller.
  - With two screens: the main one goes, the menu bar comes to the other, and covers the top of a window that the person had moved there.
  - A window dragged down with its bar behind the dock.
  - One rule repairs them: the edges of a resize stop where a move does, and a window that is out of reach for another reason comes back by as little as that takes. In a hosted run now, with each repair taken out again to see its line go red. The draft of the principles is read by the coordinator, and changed as asked.
