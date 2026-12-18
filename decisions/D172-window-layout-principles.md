---
id: D172
title: Window layouts are remembered per monitor, a window is never fully off screen, with snapping and a tiling mode; principles first
status: decided
date: 2026-12-18
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: []
specs:
  - specs/00-vision.md
---

# D172: Window layouts are remembered per monitor, a window is never fully off screen, with snapping and a tiling mode; principles first

The desktop remembers window layouts per monitor with very robust systems, never lets a window be fully off screen, offers snapping to position windows, and offers a tiling mode. The core principles are written first, and the software is built on them.

**Status:** decided on 2026-12-18 by the owner, as a longer-term goal. The principles are not written; nothing is built ([Q167](../specs/open-questions.md)).

## The decision, in the owner's words

> "For the DE: we should have very robust systems to remember window layouts per monitor and avoid user frustration. We will write core principles and then build software based on that. We should also make sure that a window can never fully be off screen, and also offer some snapping to make it easy to position windows. We will also offer a tiling mode."

## Why

The owner's reason, as given: to avoid user frustration.

## Options considered

None were compared; the owner stated the goals and the order of work: principles, then software.

## What it costs, and what is not known

The orchestrator's observations, none decided. They are questions the principles will have to answer.

- **What identifies a monitor.** "Per monitor" needs a monitor to be recognised when it comes back: by what it reports about itself, which is not always unique (two identical monitors) and sometimes missing, and by where it is plugged in, which changes with docks and cables. A layout probably belongs to a set of monitors and their arrangement, not to one monitor alone.
- **The events that lose layouts on other systems,** each of which becomes a test: a monitor unplugged and plugged back; sleep and wake, where monitors come back one at a time and late; a dock connected; a monitor that reports itself differently after waking; a change of resolution or scale; a laptop lid closed and opened; a monitor turned off by its own power saving.
- **Moving windows when a monitor leaves, and moving them back when it returns,** without the user having touched them in between; and what to do when the user did move them in between.
- **"Never fully off screen" needs a definition that helps:** a window whose title bar cannot be reached is as lost as one that is fully off screen. The rule probably has to guarantee a reachable part, and hold through every event above, and for windows an app places itself.
- **Which positions apps may ask for.** On Wayland an app does not place its own windows, which makes the desktop the single place where these rules are enforced; restoring an app's windows to where they were ([D170](D170-seamless-app-updates.md)) leans on the same memory.
- **Snapping and tiling** are named without detail: which snapping (edges, halves, quarters, to other windows), and whether the tiling mode is per desktop, per monitor or a setting, are for the design. The reference for behaviour is the classic macOS guidelines ([D063](D063-the-classic-macos-guidelines-are-the-ux-reference.md)), which have neither in this form.
- **The principles are a document the owner agrees to** before the software is built. They would sit with the guarantees to the user ([15-desktop-guarantees.md](../specs/15-desktop-guarantees.md)) or beside them.

## Links

- The vision: [specs/00-vision.md](../specs/00-vision.md).
- Open design: tracker Q167; board task T122.
