---
id: T534
title: Names: the base's placeholder namespaces move to com.rougeos
status: queued
owner: coordinator
area: os
created: 2026-12-22
updated: 2026-12-22T23:37Z
---

## Goal

The owner chose the namespace of the ids of the apps we ship (2026-12-22, T528, recorded by the desktop coordinator as D227): 'For now: com.rougeos'.

The base still uses placeholders in four kinds of place:

- the account service's name as a user-database service, io.rouge.Accounts (os/accounts, its test, specs 24 and 26). The owner's answer names app ids; the coordinator applies the same namespace to the base's own service names, so that there is one namespace and no second migration later;
- the desktop's app ids in the image's tests (io.rouge.Demo, Tasks, the prototypes): these move in the same merge as the pin that brings the framework's own move (the desktop's T533), not before;
- two lines in the desktop's elements (os/elements/kit);
- the tests' own made-up Flatpak ids under org.rouge (Test, Example, Gone and others): made up, in nobody's namespace; moved to com.rougeos.test.* for tidiness, last.

Not a build of its own: each part rides with the next change that already runs the tests it touches. The Mac work's service name (io.rouge.Biometrics, not on main yet) is the Mac coordinator's, before anything uses it.

## Done when

- [ ] The account service's user-database name is com.rougeos.Accounts, with the accounts tests green
- [ ] The image's tests use the desktop's new app ids, in the merge of the pin that renames them
- [ ] The tests' made-up ids are under com.rougeos.test
- [ ] T527's reserved namespace reads com.rougeos from the image

## Log

- 2026-12-22T18:33Z Coordinator: one more thing to ride with a later desktop pin (from the desktop coordinator): once a pin holds its T561 (an app's window size and title bar come from its package file), os/files/kit-play/apps.list and os/tests/integrity.py can drop the --size and --title-bar flags they pass for the Tasks, Files and Messages prototypes. A flag still wins over the field, so nothing breaks before; done in the merge of that pin or the one after
- 2026-12-22T22:22Z Coordinator: the desktop's move of its ids to com.rougeos (kit T533) is being built and lands on main within hours. Three places of ours name the old ids and must move in the first pin past it: os/elements/kit/painter.bst (its id check), os/elements/kit/play.bst (its namespace check), and about 40 lines of os/tests/integrity.py. No run of ours breaks before that pin: every element takes kit at a pinned commit
- 2026-12-22T23:37Z Coordinator: the desktop's ids moved on main (kit T533, bfa777b9): kit-react's namespace is com.rougeos; the framework's own apps are com.rougeos.Demo, .DevStrip, .Background, .MenuBar, .Painter, .Tasks, .Template and the two prototypes; their generated desktop entries, bus service files, user units, bus names and shell pieces' layer namespaces change name with the id. An app that already declared com.rougeos.X (Files) is byte for byte unchanged. The Files branch's pin (dda277c7) is before this. So this task's part for the desktop is the next pin's: os/elements/kit/painter.bst, os/elements/kit/play.bst, os/tests/integrity.py, and whatever names a shell piece's file
