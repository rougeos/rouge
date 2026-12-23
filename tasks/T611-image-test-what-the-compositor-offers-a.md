---
id: T611
title: Image test: what the compositor offers a sandboxed app is a list in the repository, and a new global fails the test
status: queued
owner: coordinator
area: os
created: 2026-12-23
updated: 2026-12-23T07:49Z
---

## Goal

A sandboxed app is offered whatever the compositor offers every client: the compositor cannot yet tell a sandboxed client apart (the desktop's task T609 builds that).

Read from the compositor's source on 2026-12-23 by the desktop coordinator: nothing that reads the screen or injects input is offered to anyone today, and the layer shell and the painter protocol are kept to the shell's own processes.

So that this stays true without anyone reading the source at each pin, the image's graphics test lists what a sandboxed client finds in the compositor's registry and compares it with a list kept in the repository. A new global makes the test fail until someone has ruled on it and added it to the list.

It goes with the next compositor pin, which is also T609's before: the material is in the list, offered.

## Done when

- [ ] The graphics test starts a sandboxed client, reads the compositor's registry from inside the sandbox and compares the names with a list in the repository; a name not in the list fails the test
- [ ] The layer shell and the painter protocol are not in what the sandboxed client finds
- [ ] The list says, for each global, who ruled that a sandboxed app may have it; the material is marked as waiting on the owner (T609)
- [ ] os/docs/apps.md says what a sandboxed app is offered by the compositor and where the list is

## Log

- 2026-12-23T03:43Z Coordinator: the list has two columns from the start, per global: the rule for a client with no security context (a program of the image, or anything unsandboxed of the person's) and the rule for a sandboxed one; a third value, 'ours only', when T527's start-time half exists
- 2026-12-23T05:20Z Coordinator: for this list when it is written, from the desktop coordinator: the compositor does not implement text-input-v3 yet (the app model's row is corrected on main); its design comes with the emoji picker (kit T616) and will be something new a client receives from the compositor, brought to me and to both outside readers before any build. Until then GTK 4 and Qt 6 apps in our session have no input method
- 2026-12-23T06:55Z Coordinator: the owner has ruled on the window material, as relayed by the desktop coordinator (T609: 'Yes, every app may use it'). The list marks it as allowed by the owner, no longer as waiting. It arrives with the next desktop pin after 96c35739, so this test goes with that pin
- 2026-12-23T07:49Z Coordinator: a second global is coming: xdg_activation_v1 (T511's step 2), proposed for every app; kit was asked to put it to the owner first (D184)
