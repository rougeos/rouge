---
id: T2649
title: Apps that run: a start that still waits for the person's answer is not running yet
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-29
updated: 2026-12-29T19:33Z
parent: T2412
---

## Goal

Task Manager shows an app as running while the desktop still asks whether it may start (seen on image 28, job 52584505153: 2.2 MB, which is Flatpak's own program waiting for the answer).

The session's service manager calls such a unit running, as Flatpak's program does run. `apps.runs` and `apps.copies` pass that on. They should say `starting` until the app itself has been started in its sandbox.

To find out first: what says so reliably and cheaply. The candidates are Flatpak's own record of a sandbox that is up, and the permission service, which knows each start that waits.

## Done when

- [ ] A start that waits for the person's answer is starting in apps.runs and apps.copies, and running once the app is there; a no ends it with no word of a fault
- [ ] An app that is no Flatpak is as before, and nothing is read again and again to know it
- [ ] A check is red without it; tried on an image by Apps

## Log

- 2026-12-29T19:28Z The contract, agreed with the Apps coordinator: a launch that still waits for the answer is in neither `apps.running` nor `apps.copies` until the app has started, also when another copy of the same app runs. `apps.runs` alone has a state, and says `starting`.
- 2026-12-29T19:33Z started
- 2026-12-29T19:33Z Choice, before building. What says it: the start's main process. Our Flatpak (patch 0014) asks and waits before it makes any sandbox: no scope and no instance record exist while the question stands, and the same process stays the unit's main process.
  - So the units helper judges a service's start as not started while its main process is 'flatpak run' and in no Flatpak scope. It looks once when the run is new or becomes active, and again when a scope appears, which is a signal it already follows.
  - Not the permission service: it has no list of waiting starts and cannot tie one to a unit. Not the instance record: it is another folder to watch and still needs tying by process.
  - Nothing is hidden for ever: only the unit that 'flatpak run' still sits in is left out; once it is in its scope the scope shows itself. A terminal launch has no app unit while it waits. Anything else that is the main process (no Flatpak) is as before.
