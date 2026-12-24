---
id: T992
title: Store — Check how an app can ship a catalog reader
status: done
owner: t656-app-package
area: kit
created: 2026-12-23
updated: 2026-12-23T23:32Z
parent: T989
---

## Goal

A Store search matches thousands of local AppStream entries with T987. The T989 trial ran a JavaScript worker beside the app and passed an open file to a private compiled reader. It used local samples and existing Kit lock versions.

Can the signed Store package and start that worker and a per-architecture reader with Kit today? Identify an existing route or the smallest missing support. Keep file access and OS approval in T516. No shared XML API requested.

## Done when

- [x] Describe the supported path or gap for a second entry point, binary location, stopping a read, limiting resources and app exit. Include both Linux targets.
- [x] Tell Apps and OS which part belongs to packaging and which can be tested now without changing the app sandbox.

## Log

- 2026-12-23T19:35Z assigned: t656-app-package
- 2026-12-23T19:35Z started
- 2026-12-23T19:40Z Page of facts sent to the coordinators of Kit, Apps and OS. No code.
  - A second worker works with today's Kit: the app's one bundle started again in another role (26 ms for the first, 15 ms after, measured on a Mac).
  - A compiled program cannot be packaged today: the packager refuses the file and its mode. The page names the four parts that are missing.
  - Tried in plain Node on both Linux architectures (gh-51421053950, gh-51421072319): ending a worker does not end a program it started, and a program outlives the app unless it is made to end.
  - Recommended: the reader as WebAssembly in the second worker, first. Not known yet: its speed, and whether the base's Rust can build for it.
  - Not run: anything inside a Flatpak.
- 2026-12-23T19:40Z checked: Describe the supported path or gap for a second entry point, binary location, stopping a read, limiting resources and app exit. Include both Linux targets.
- 2026-12-23T19:40Z checked: Tell Apps and OS which part belongs to packaging and which can be tested now without changing the app sandbox.
- 2026-12-23T19:40Z checked: Describe the supported path or gap for a second entry point, binary location, stopping a read, limiting resources and app exit. Include both Linux targets.
- 2026-12-23T19:40Z checked: Tell Apps and OS which part belongs to packaging and which can be tested now without changing the app sandbox.
- 2026-12-23T19:40Z done
- 2026-12-23T23:32Z The recommendation in the result no longer holds: the base cannot build WebAssembly
  - The OS coordinator read it in the base's own files: its Rust and its LLVM are built without that target, and an LLVM of our own is too much for one small reader.
  - Their recommendation is a native program, which was also the faster one in the figures of Apps.
  - An app cannot package a compiled program of its own today (point 2 of the page). If Apps chooses it, that is work for Kit, and a task of its own.

## Result

The page of facts went to Apps and OS.

A second JavaScript worker works today: the app's one bundle, started again in another role. A compiled program of the app's own cannot be packaged today.

Recommended to try first: the same reader as WebAssembly in that worker. It is one file for both architectures, ends with the app, and has a hard limit of memory. Its speed is for Apps to measure; whether the base's compiler can build it is asked of OS. Kit's part, a line in the build and the licenses, is a task of its own once Apps has chosen.
