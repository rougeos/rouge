---
id: T376
title: Accessibility: every window's root node is named Demo
status: in-progress
owner: t298-bar-pictures
area: kit
created: 2026-12-22
updated: 2026-12-23T18:53Z
---

## Goal

A window's root accessible node is named "Demo" in every app, most likely a default of the renderer's backend, not the app's name.

Found by the localization agent on 2026-12-22 while writing the check that every text is a message (T170): the check has to skip that node.

A screen reader would announce every window of ours as "Demo".

## Done when

- [ ] The root accessible node of a window carries the window's title (the app's name), on Linux and on macOS
- [ ] A conformance check reads it in two apps
- [ ] T170's pseudo-language check no longer skips the node

## Log

- 2026-12-22T00:49Z assigned: kit coordinator (queued, not started)
- 2026-12-23T18:43Z assigned: t298-bar-pictures
- 2026-12-23T18:44Z started: By reading: the root's name is the app's declared name (kit.name), which the launcher hands the window as its title. "Demo" was the demo's own name: our test helper starts every test app from the demo's folder, so it runs under the demo's declaration. Next: a check in two apps that shows it, and the pseudo-language check reading the node.
- 2026-12-23T18:53Z The check is written, on a branch of its own, kit/t376-window-names, from T544's (it needs its reader for both systems); a hosted job runs it.
  - Two apps declared under different names are started, and each window's name is read in the inspect tree and from outside: over AT-SPI on Linux, over the system's accessibility interface on macOS.
  - The Tasks app's pseudo-language check starts under the app's own declaration and reads the window too: its name must be Tasks. The job also runs it the old way, in the demo's folder, to see it fail.
  - Seen by reading, not part of this task: on Linux the object above the window, the application itself, is named after the program file, which is node for every app of ours. The name is given inside the renderer.
