---
id: T686
title: Flatpak: an app that gets no scope of its own does not start
status: done
owner: coordinator
area: os
created: 2026-12-23
updated: 2026-12-23T12:51Z
---

## Goal

An installed app that cannot be given a control group of its own does not start.

Our services know a sandboxed app only by its scope, app-flatpak-<id>-<n>.scope (os/peer, os/docs/service.md). Flatpak asks the person's service manager for that scope, and when it does not get one it runs the app all the same, in the group of whoever started it. Upstream calls the group 'just nice to have'. On our image such an app looks like the person's own program.

A sandboxed app cannot ask for that directly. It can ask Flatpak's portal for many sandboxes at once, though, and whether that can make the manager too slow to answer has not been tried.

T661's rule for a second start of an app (kit/docs/proposals/second-start.md) relies on the scope too.

## Done when

- [x] Flatpak on our image refuses to start an app whose scope was not made, with a line that says why; checked by reading the process's own control group after the request, not only the answer
- [x] A line for a folder under xdg-run/app is refused in the ceiling's file and in a grant file (T661, question 1)
- [x] Image tests: the manager's socket hidden (T213's case) starts nothing; the normal start, a start by the portal and one with a grant still work
- [x] Tried: many starts at once through the portal; the result is written here
- [x] os/docs/service.md, os/peer's notes, os/docs/flatpak-ceiling.md and os/docs/upstream.md say what holds now

## Log

- 2026-12-23T08:37Z OS coordinator: the desktop coordinator asks for one image test when PrivateTmp is turned on for apps of the image: a Flatpak with no scope of its own and a filtered session bus calls such an app and is refused. There the sandbox is known only by its proxy's process name, xdg-dbus-proxy, and a rename in Flatpak would go unseen without that test
- 2026-12-23T08:59Z started
- 2026-12-23T08:59Z Delegated agent: started, on base/scope-and-entries from main. The code is read first.
- 2026-12-23T09:09Z Read: every start of an app, of a runtime started by itself, of the portal's sub-sandboxes and through the library goes through one function, always with an instance number, so with a scope asked for.
  - Two others do not: flatpak build asks for one when it can and goes on without; the extra-data script of an install never asks.
  - The patch is written and compiles against the pinned release: no scope, no start; the process reads its own control group after the manager's job; the wait has an end.
  - A line for xdg-run/app, or for a path that leads there, is refused by the ceiling's reader.
- 2026-12-23T09:10Z Pushed to base/scope-and-entries with its tests (F11 in the accounts tests, more lines in F9), the notes and the list of patches; a run with lint and the Flatpak tests is on.
  - A virtual machine from main's last image is being made for the trial of many starts at once.
- 2026-12-23T09:51Z Tried in a virtual machine of main's image (aarch64, 3 GB), with the image's Flatpak and with the patched one: many starts at once through the portal, from one program inside a sandbox.
  - 100 (before only), 300 and 600 calls sent at once: every copy seen running was in a scope of its own, before the patch and after it. 600 is what that machine's memory holds; more was not tried.
  - At 600 some starts fail, with both: 26 of 600 before, 8 of 600 after. Each had its scope; Flatpak's own cleaning had removed the start's folder. Nothing runs outside a scope by it.
  - The manager stopped for 32 seconds during one start: the start waits and gets its scope, with both.
  - What does start an app without a scope before the patch: the manager's socket hidden, and a scope whose job fails after the manager has said yes (no control group could be made). With the patch neither starts, and the line says why.
  - flatpak build still runs with no manager, by choice.
- 2026-12-23T09:51Z The whole step of the image test (F11) and the ceiling's (F9) pass in that machine with the patched Flatpak; F11 takes about 5 seconds. The branch's run is still building.
- 2026-12-23T10:03Z First run (51294640484): lint and every accounts job green but the one with F11. Its new last part, twenty starts at once, had six calls that were never made: the app's own bus proxy had its queue full. The 14 copies that ran were all in their scopes; the refusals and the other starts passed.
  - The test now asks again. 8 of 8 in the virtual machine, 3 of them with the machine kept busy. The full run is on.
- 2026-12-23T10:04Z Main merged into the branch (app delivery and the Mac variant had landed); the full run is 51304843662.
- 2026-12-23T10:56Z The full run 51304843662 is green on every job that ran, at a0c373806, with main merged in. F11 passes there with the patched Flatpak built into the image, in 1.8 seconds; F9 passes with the refused folders.
  - Ready for the coordinator. The trigger-line commit is to be taken out at the merge.
- 2026-12-23T12:50Z checked: Flatpak on our image refuses to start an app whose scope was not made, with a line that says why; checked by reading the process's own control group after the request, not only the answer
- 2026-12-23T12:50Z checked: A line for a folder under xdg-run/app is refused in the ceiling's file and in a grant file (T661, question 1)
- 2026-12-23T12:50Z checked: Image tests: the manager's socket hidden (T213's case) starts nothing; the normal start, a start by the portal and one with a grant still work
- 2026-12-23T12:50Z checked: Tried: many starts at once through the portal; the result is written here
- 2026-12-23T12:51Z checked: os/docs/service.md, os/peer's notes, os/docs/flatpak-ceiling.md and os/docs/upstream.md say what holds now
- 2026-12-23T12:51Z Coordinator: landed on main in 5f90945bc. Run 51321122960 green, F11 among its tests
- 2026-12-23T12:51Z done
