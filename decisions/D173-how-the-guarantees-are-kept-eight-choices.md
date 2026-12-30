---
id: D173
title: "How the system keeps the guarantees to the user: eight choices (devices by permission, an automatic restart of a stalled desktop, a dialog when memory runs out, and five more)"
status: decided
date: 2026-12-18
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D197, D225, D484]
refines: [D084, D085, D086, D087, D088, D143]
specs:
  - specs/32-guarantees-base-system.md
  - specs/15-desktop-guarantees.md
---

# D173: How the system keeps the guarantees to the user: eight choices

The owner answered the eight questions that the design for the five guarantees ([D84](D084-the-way-back-to-the-desktop-always-works.md) to [D88](D088-in-use-messages-name-the-responsible-app.md)) had left to them. An app reaches a device directly when it asked for that permission and the user allowed it; a desktop that stops answering is ended and started again automatically after a deadline; when memory runs out, apps are paused and the user chooses what to quit; and five smaller choices, listed below.

**Status:** decided on 2026-12-18 by the owner, in answer to a question on the task board (task T114). Nothing of it is built. The design that carries it is [spec 32](../specs/32-guarantees-base-system.md).

## Context

The five guarantees say what the user can always count on: the way back to the desktop always works (D84), no app runs in the background unseen (D85), the desktop always takes priority (D86), use of the camera and the microphone is always shown (D87), and a message that says a thing is in use names the app that holds it (D88). The owner means them as principles of the whole operating system. A design for the base system's share was written on 2026-12-18 (spec 32). It ended in eight questions that were the owner's to answer, each with the options and the OS coordinator's leaning. The owner took the leaning in four of them and chose differently in four.

## The eight choices, in the owner's words

| | Question | The owner's answer | The coordinator had leaned to |
| --- | --- | --- | --- |
| 1 | May an app open devices directly (camera, microphone, raw input, USB)? | "App will be able to open devices based on the permissions they've requested and that were allowed to them in the initial popup on first open and/or on device-specific request later on, like we discussed before." | Never for now |
| 2 | If the desktop itself stops answering, may the system restart it, which closes the open apps' windows? | "It is paramount that we build the desktop in a way that this doesn't happen. But yes if it DOES happen we should automatically kill it and restart it after a deadline." | Only while the user holds the way-back action |
| 3 | When memory runs out, what happens to the app chosen? | "We pause apps and open a dialog to ask the user what to kill, like on macOS." | Ending an app with no window at once; pausing and asking for an app with a window |
| 4 | How does an app get to start at sign-in? | "Yes. API for that, system dialog, default no." | The same |
| 5 | May an app keep running after its last window closes? | "Yes, but only if it shows a status icon." | Only with the background permission |
| 6 | May an app learn which other app holds a file or a port it was refused? | "Not more than linux allows today. What I had in mind was more that the system should know so that it can provide this info in system errors/dialogs." | Yes: name and icon |
| 7 | When no app holds the thing, is a plain name for the system part acceptable ("the printing service", "another person signed in"), with the technical detail behind "more information"? | "Yes." | The same |
| 8 | Do screen recording and location get the same always-visible indicator as the camera and the microphone? | "Yes." | The same |

## Options considered

They are listed in full in spec 32, section 7. In short:

1. Devices: never directly; off by default with a switch per app; or as the app asks. The owner chose that an app gets what it asked for and the user allowed.
2. A stalled desktop: restarted automatically after a stall; only when the user holds the way-back action; or never. The owner chose automatically, after a deadline.
3. Out of memory: the chosen app is ended at once and the user told; it is paused and the user asked; or every app is paused and the user picks, as in macOS's "out of application memory" window. The owner chose the last.
4. Starting at sign-in: covered by the first-launch dialog; asked at the moment the app requests it, default no; or only the user adds it in Settings. The owner chose the second.
5. Running with no window: any app, always shown; or only with the background permission. The owner set a different condition: only an app that shows a status icon.
6. Who holds a thing: an app may be told the name and icon; only the system's own dialog names it; or full detail. The owner chose that apps learn no more than Linux lets them today, and that the system knows.
7. and 8.: yes or no.

## Why

The reasons the owner gave, and no others:

- For 2: "It is paramount that we build the desktop in a way that this doesn't happen." The automatic restart is the last resort for a case that should not occur, not the means of keeping the guarantee.
- For 3: "like on macOS".
- For 6: "What I had in mind was more that the system should know so that it can provide this info in system errors/dialogs." The purpose of D88 is that the system's messages name the holder; it was not meant as a new thing apps can find out about each other.
- For 1: "like we discussed before", which points to the permission dialog at first launch ([D143](D143-one-permission-dialog-at-first-launch.md)).
- For 4, 5, 7 and 8 no reason was given beyond the answer.

## What it costs, and what follows

This part is the OS coordinator's reading of the answers, not the owner's words.

- **Devices (1).** The design had proposed that no app ever opens a camera, a microphone or an input device itself, which would have made D84 and D87 simple to keep and would have broken some video-call apps and games. With this answer those apps can work, and the two guarantees must hold against an app that holds a device directly: the indicator has to see the device being opened, not only the sound and camera services, and the way back to the desktop has to work while an app reads input devices itself. Spec 32 had these as a backstop; they become required. What an app did not ask for, or the user blocked, stays denied by the sandbox.
- **Devices and D143.** D143 says that after the first-launch dialog an app causes no more permission dialogs. The owner's answer also names a "device-specific request later on". This record takes the answer as said: a later request for a specific device is possible. How the two fit is part of how D143 is carried out ([Q141](../specs/open-questions.md)).
- **A stalled desktop (2).** The system needs a watchdog that the desktop must answer, and it ends and restarts a desktop that has not answered by the deadline. Open: the length of the deadline, how a stall is told from a slow moment, and whether apps and their windows can survive the restart.
- **Out of memory (3).** The dialog has to appear when memory is exhausted, so the desktop and that dialog need memory set aside that apps cannot take, and pausing has to free enough for it to draw. Open: what is done with things that have no window (agents, development environments), which the answer does not single out, and what happens when the user does not answer; the kernel's own last resort stays underneath.
- **Starting at sign-in (4).** An interface for an app to ask, a dialog shown by the system at that moment with "no" as the default, and a list in Settings that the user can change.
- **Running with no window (5).** An app with no window and no status icon is ended. Open, for the design of the indicator ([Q200](../specs/open-questions.md)): whether the status icon is the app's own item in the menu bar or the system's indicator of background apps, and whether showing one needs a permission.
- **Who holds a thing (6).** The service that answers "who holds this?" is for the system: its own dialogs and our own system apps, the Files app among them. There is no new interface through which a sandboxed app learns about other apps. So a message that names the holder is one the system shows, which the framework's error dialogs must allow for.
- **Plain names (7) and the indicator for screen recording and location (8)** go into the designs of D88's messages and D87's indicator as written.

## Supersedes

Nothing. It refines D84 to D88 by settling how they are kept, and D143 in the one point above.

## Links

- [Spec 32](../specs/32-guarantees-base-system.md): the design for the base system, section 7 for the eight questions.
- [Spec 15](../specs/15-desktop-guarantees.md): the guarantees themselves.
- [D143](D143-one-permission-dialog-at-first-launch.md): the permission dialog at first launch.
