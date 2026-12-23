---
id: T686
title: Flatpak: an app that gets no scope of its own does not start
status: in-progress
owner: coordinator
area: os
created: 2026-12-23
updated: 2026-12-23T09:10Z
---

## Goal

An installed app that cannot be given a control group of its own does not start.

Our services know a sandboxed app only by its scope, app-flatpak-<id>-<n>.scope (os/peer, os/docs/service.md). Flatpak asks the person's service manager for that scope, and when it does not get one it runs the app all the same, in the group of whoever started it. Upstream calls the group 'just nice to have'. On our image such an app looks like the person's own program.

A sandboxed app cannot ask for that directly. It can ask Flatpak's portal for many sandboxes at once, though, and whether that can make the manager too slow to answer has not been tried.

T661's rule for a second start of an app (kit/docs/proposals/second-start.md) relies on the scope too.

## Done when

- [ ] Flatpak on our image refuses to start an app whose scope was not made, with a line that says why; checked by reading the process's own control group after the request, not only the answer
- [ ] A line for a folder under xdg-run/app is refused in the ceiling's file and in a grant file (T661, question 1)
- [ ] Image tests: the manager's socket hidden (T213's case) starts nothing; the normal start, a start by the portal and one with a grant still work
- [ ] Tried: many starts at once through the portal; the result is written here
- [ ] os/docs/service.md, os/peer's notes, os/docs/flatpak-ceiling.md and os/docs/upstream.md say what holds now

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
