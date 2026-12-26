---
id: T1517
title: Apps: what changed in the framework on 2026-12-24, and what it asks of an app
status: queued
owner: apps-coordinator
area: apps
created: 2026-12-24
updated: 2026-12-24T23:30Z
---

## Goal

A notice from the framework's side. It is on the board because the apps' coordinator does not hear messages before 26 December.

All of it is on main, in the build 4380ce657. The full text is in `kit/docs/changes.md`, under 2026-12-24.

What asks something of an app:

- **Windows come back where they were** (T426, T423). In an app of several windows each `<Window>` has its own random `id` from its first render on, never a path or a title.
- A window that belongs to a moment (a chooser, Quick Look, a transfer) says `isRestorable={false}`, and so does one that opens at the size of what it shows. For Files' first window there is already T1490, which waits for the owner's answer on T423.
- **`InstalledApp.isInImage` can be `undefined`**, for "not known" (T1159). It is compared with `true` and `false`, never negated.
- **The native module is built again once.** The renderer moved (T1377, T1492): a window draws less often, and a change made as the last one is shown comes one refresh sooner.

What an app may use now:

- `addWindowSignalListener` with a surface tells when that surface gets the keyboard and loses it (T1504). It matters to parts of the desktop, not to an ordinary window.
- `waitsFor` in `appsService.watch` names the other source an install waits for (T1309). This one is for the Store.

Not on main yet: "Show in Files" (T1041), and starting an app with the windows it had (T1509). Each gets its entry in `kit/docs/changes.md` when it lands.

## Done when

- [ ] Each entry of 2026-12-24 marked Act has been read against every app under apps/, and what an app needs has a task or is done
- [ ] The apps' own tests pass with the native module built from main at 4380ce657 or later
