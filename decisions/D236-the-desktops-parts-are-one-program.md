---
id: D236
title: The desktop's parts are one program, and Files is an app of its own
status: decided
date: 2026-12-23
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D086, D509]
specs:
  - specs/13-app-framework.md
  - specs/34-session.md
---

# D236: The desktop's parts are one program

The menu bar, the dock, the notifications, the overlays and the launcher run as one program. Files is an app of its own, and its process also holds the file dialogs, the copy dialogs and Quick Look.

**Status:** decided on 2026-12-23 by the owner, on task T323. The program was built the same day with the menu bar as its first part (T809). The other parts join it as they are built.

## Context

The session held 1,090 MB right after sign-in on the test computer. About 480 MB of it was a demo, a development tool and an app that only the test image starts. The desktop itself was about 610 MB: the background 183, the menu bar 137, Files 156, and everything else about 130, the compositor included.

Each part brought its own copy of the same machinery: the engine that runs the interface's code, the drawing code, the graphics driver's memory. That is about 110 MB a program, whatever the program draws, and three more parts are still to come.

The owner had said of the first figure: "more than 1GB of ram on boot sounds like a lot. How come we're using so much."

## Options considered

- One program for each part, as today: about 1 GB in all with five parts.
- One program for all the parts: about 650 MB in all.
- Waiting until all five parts exist.

Both totals are estimates. They include Files and the rest of the session.

Measured later that day on a build machine, for the parts alone: five parts took 276 MB as one program, and 826 MB as five.

## Decision and reasons

The owner: "I would do one program for the desktop parts, and then have files be its own app (with file dialogs, copy dialogs, and quick look part of that process)".

The owner gave no further reason beside the memory. The coordinator had recommended one program for that reason alone: the machinery is there once.

The owner added what belongs to Files. It confirms D509 for the dialogs, and it settles what D509 left open: Quick Look runs in the Files process.

## What it costs

- If the program crashes, the bar, the dock and the others vanish together for under a second and come back. Windows stay where they are (D86). Before, only the part that crashed blinked.
- A busy part can slow the others. An error in one part's interface code must stop at that part.
- The framework has to show several desktop surfaces from one process (T808).

## Told with the question

The wallpaper is drawn by the compositor as a plain picture, in either case, with no program of its own (T810). It is then not animated on the desktop; the lock screen's still can be. The owner answered without speaking of it.

## Not covered

The lock screen. It is a piece of the session's security and stays apart until its own design says otherwise.
