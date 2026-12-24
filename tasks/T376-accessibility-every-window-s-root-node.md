---
id: T376
title: Accessibility: every window's root node is named Demo
status: done
owner: t298-bar-pictures
area: kit
created: 2026-12-22
updated: 2026-12-23T20:41Z
---

## Goal

A window's root accessible node is named "Demo" in every app, most likely a default of the renderer's backend, not the app's name.

Found by the localization agent on 2026-12-22 while writing the check that every text is a message (T170): the check has to skip that node.

A screen reader would announce every window of ours as "Demo".

## Done when

- [x] The root accessible node of a window carries the window's title (the app's name), on Linux and on macOS
- [x] A conformance check reads it in two apps
- [x] T170's pseudo-language check no longer skips the node

## Log

- 2026-12-22T00:49Z assigned: kit coordinator (queued, not started)
- 2026-12-23T18:43Z assigned: t298-bar-pictures
- 2026-12-23T18:44Z started: By reading: the root's name is the app's declared name (kit.name), which the launcher hands the window as its title. "Demo" was the demo's own name: our test helper starts every test app from the demo's folder, so it runs under the demo's declaration. Next: a check in two apps that shows it, and the pseudo-language check reading the node.
- 2026-12-23T18:53Z The check is written, on a branch of its own, kit/t376-window-names, from T544's (it needs its reader for both systems); a hosted job runs it.
  - Two apps declared under different names are started, and each window's name is read in the inspect tree and from outside: over AT-SPI on Linux, over the system's accessibility interface on macOS.
  - The Tasks app's pseudo-language check starts under the app's own declaration and reads the window too: its name must be Tasks. The job also runs it the old way, in the demo's folder, to see it fail.
  - Seen by reading, not part of this task: on Linux the object above the window, the application itself, is named after the program file, which is node for every app of ours. The name is given inside the renderer.
- 2026-12-23T19:01Z Linux result (gh-51411906310, arm64, b6772521 as the job names it; branch head pushed at the start of the job).
  - The window's name is the declared one in both apps, in the inspect tree and over AT-SPI: three runs of three. The Tasks checks: 118 pass, the pseudo-language check among them, which now reads the window.
  - Run the old way, in the demo's folder, that check fails: it reads Demo where Tasks is expected. So Demo was the test helper's folder, not a default of the renderer's backend; no product code changes.
  - Not seen yet: macOS. The same check runs in the macOS step that T544 adds.
- 2026-12-23T19:01Z Correction to the entry above: the commit the job checked is 1ccb4efa0, the head of kit/t376-window-names.
- 2026-12-23T19:01Z checked: A conformance check reads it in two apps
- 2026-12-23T19:01Z checked: T170's pseudo-language check no longer skips the node
- 2026-12-23T20:09Z On main in 8ca47073f. Its first item is checked when its author has read the macOS lines of 51420238207.
- 2026-12-23T20:09Z Read on macOS in tree D's run (51420238207, its macOS job): `description.window-name` passes. The two apps, Descriptions and Another App, have their own names in the inspect tree and as read from outside. The arm64 half was read before (gh-51411906310). x86_64 is still running.
- 2026-12-23T20:09Z checked: The root accessible node of a window carries the window's title (the app's name), on Linux and on macOS
- 2026-12-23T20:40Z The x86_64 half of main's run 51420238207 (8297f3d5e) has ended: every start-failures line passes there too, 26 of 26, and lifetime's sway half.
- 2026-12-23T20:41Z done

## Result

Every window's root node carries its title on Linux and macOS, and an app that fails at its start ends with one line that names the error. On main in tree D (8297f3d5e); read on arm64, macOS and x86_64 (run 51420238207).
