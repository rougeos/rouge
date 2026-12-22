---
id: T558
title: Framework: an app declares what it opens; an open launch for anything else is refused
status: in-progress
owner: app lifetime agent
area: kit
created: 2026-12-22
updated: 2026-12-22T18:21Z
---

## Goal

Found in T486's step 2 (a launch reaches the running app): every app with an id accepts an "open these paths" launch. Kit checks who the caller is and the form of the paths, and answers success to the caller whatever the app then does with them.

So a caller is told a file was taken by an app that cannot open it, and nothing in the system knows which app opens which kind of file. Files will need that the day a double click on a file must open something.

Two parts, the first small:

- An app declares what it opens (kinds of files, folders, or nothing) in the kit section of its package file. An "open" launch for an app that declares nothing, or not that kind, is refused on the bus with a named error, before the app is started.
- Which app opens a kind of file by default, and how the user changes it: a design with the apps coordinator (Files, Settings) and the OS coordinator (what a sandboxed app may ask to have opened), not built here.

## Done when

- [ ] The declaration and the refusal, with checks: an app that declares nothing refuses an open launch with a named error and is not started; one that declares folders takes a folder and refuses a file
- [ ] kit/docs/changes.md says it, and the apps coordinator is told
- [ ] A short design for defaults by kind of file, with the apps and OS coordinators' needs, read by the coordinator

## Log

- 2026-12-22T17:55Z From the apps coordinator, 2026-12-22: the declaration must allow for an app that opens some folders and not every folder (Files opens folders under Home). So the declaration says kinds, and the app itself may still refuse a given path after it is started: that refusal needs a way back to the caller, or at least must leave the app's view as it was. Defaults by kind of file stay a separate design with Settings and the OS coordinator.
- 2026-12-22T18:21Z assigned: app lifetime agent
- 2026-12-22T18:21Z started
- 2026-12-22T18:21Z Given to the agent that built the launch. Its plan: a short reading first, since a refusal before the app is started must sit where the start happens (the launcher and the service file the bus starts the app from), not only in the running app; the options and a recommendation come to the coordinator before any code.
