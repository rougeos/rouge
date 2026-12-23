---
id: T808
title: Framework: several desktop surfaces in one program
status: queued
owner: t258-painter
area: kit
created: 2026-12-23
updated: 2026-12-23T13:59Z
---

## Goal

The owner, 2026-12-23, on T323: "I would do one program for the desktop parts, and then have files be its own app (with file dialogs, copy dialogs, and quick look part of that process)" (D236).

Today a process shows one desktop surface: a second <ShellSurface> is warned of and not shown. One program for the bar, the dock, the notifications, the overlays and the launcher needs several at once, each with its own place, size, layer and screen.

What must hold: a script error in one surface leaves the others standing, a surface that is not shown costs next to nothing, and the menus and keyboard focus of each work as they do today.

## Done when

- [ ] Two and five surfaces in one process, opened and closed at run time, each with its own layer, size and input, checked under our compositor
- [ ] An error thrown in one surface's tree takes down that surface only, and it comes back
- [ ] The memory of one, two, three and five surfaces in one process measured beside one process each, on the software path and, by the base system's coordinator, on the test PC's GPU
- [ ] kit/docs/shell-surfaces.md says it, and changes.md has its entry

## Log

- 2026-12-23T12:38Z A first shape of the interface sent to T809's agent and the coordinator, from reading only; the work starts after T668 and T762.
  - Any number of <ShellSurface> in a program, and a new <Part name> around each part of the desktop, where an error stops and from which the part is mounted again.
  - Each surface with a tree and frames of its own in the backend; React stays one root.
  - Found: an error thrown in an event handler, a timer or a promise ends the app's whole JavaScript thread today, so a boundary alone is not enough.
  - First step when it starts: the memory of 1, 2, 3 and 5 surfaces in one process.
- 2026-12-23T12:39Z The coordinator's answers on the first shape (#5810):
  - <Part> is where an error stops: yes.
  - The framework installs the handler for errors in timers and promises when a program uses <Part>, and its line names the part when it is known.
  - A part that fails over and over stays down after a few tries, with one line saying so; the others go on. The compositor's own start limit stays for the whole program.
  - A display given by name is part of this task.
  - The memory of 1, 2, 3 and 5 surfaces in one process is measured and sent before the rest is built.
- 2026-12-23T12:41Z Correction to my first entry: an error in an event handler is caught and logged today (T809's agent, and seen in reconciler.ts). Timers, promises and async handlers do end the app's thread.
  - Proposed split with T809, if the coordinator agrees: T809 writes <Part>, its tries, the handler and the exit when the thread ends. This task does the surfaces.
  - Accepted from T809's design (kit/docs/proposals/desktop-program.md on its branch): a surface is known by its name, so one removed and mounted again in one update stays on screen; a second one of the same name is not shown, with a line.
- 2026-12-23T12:55Z The memory job is written, not sent: 1, 2, 3 and 5 surfaces in one process, beside one process each, on both painters; then five with four removed.
  - It uses a trial of several surfaces that has never been compiled. It goes after T668's and T762's jobs.
- 2026-12-23T13:59Z The memory job is in the line (20261223-135909-1a90).
