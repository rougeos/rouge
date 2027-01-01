---
id: T2970
title: Dev environments: a linked editor's own terminal opens in the environment
status: done
owner: os-coordinator
area: os
created: 2026-12-31
updated: 2027-01-01T07:00Z
parent: T826
---

## Goal

Tried on the test PC with image 35 (T2358). After a person links VS Code or Zed to an environment, the editor's own terminal still opens inside the app's sandbox, without the person's tools. Only a setting of the app's own changes that. Zed, as packaged on Flathub, does not start at all once linked.

What worked in the trial, with no setting in either app:

- `SHELL` in the linked app names a small program. At a terminal it opens the environment's shell in the same folder. Without a terminal it is the app's own shell, because editors also ask it for their variables.
- Zed gets `ZED_FLATPAK_NO_ESCAPE=1`, its own switch. Without it Zed tries to start itself outside its sandbox and ends.

VS Code's terminal and build task, and Zed's terminal, then ran in the environment.

## Done when

- [x] A linked app is given `SHELL` and the program at its start; an app that is not linked, or has dev mode off, is not
- [x] At a terminal the program opens the environment's own shell in the folder it was started from, also where the environment has no bash
- [x] Without a terminal it runs the app's own shell
- [x] Zed starts once linked, and its terminal opens in the environment
- [x] A test on an image covers a linked app, an unlinked one and dev mode off
- [x] VS Code and Zed from Flathub are tried on the test PC with no setting changed

## Log

- 2026-12-31T16:38Z started
- 2026-12-31T16:45Z Commit 533f75e15a on base/linked-shell (local, not pushed): SHELL for a linked app (Flatpak patch 0024), Zed's switch, tests and README.
  - Passed: flatpak-folders.py against the patched Flatpak (linked, not linked, Don't Link, dev mode off, sub-sandbox, overrides), test_linked_shell.py, check-sources.
  - Not yet run: the new F38 rows on an image; VS Code and Zed from Flathub on the test PC.
- 2026-12-31T16:45Z checked: A linked app is given `SHELL` and the program at its start; an app that is not linked, or has dev mode off, is not
- 2026-12-31T16:45Z checked: Without a terminal it runs the app's own shell
- 2026-12-31T16:50Z Read whole and accepted; it is in image 37's working branch. Still open: its rows on a built image, and VS Code and Zed from Flathub on the test PC with no setting changed.
- 2026-12-31T21:47Z Repaired in image 37: the change added a line to the tests' Flatpak repository that was there already, and the second one stops the repository from being built, so every test with a Flatpak app would have failed. Found by the agent of the file dialogs in a virtual machine, before the image's run came to those tests. The run was started again.
- 2027-01-01T02:30Z On main with image 37 (02c7e56a1a).
- 2027-01-01T02:30Z checked: A test on an image covers a linked app, an unlinked one and dev mode off
- 2027-01-01T02:30Z checked: At a terminal the program opens the environment's own shell in the folder it was started from, also where the environment has no bash
- 2027-01-01T07:00Z Tried on the test PC with image 37, VS Code and Zed from Flathub, both linked, no setting changed in either.
  - VS Code: its terminal opens in the environment, in the project's folder. A file made there is in the project and belongs to the person.
  - Zed: starts while linked, opens its project, and its terminals are in the environment.
- 2027-01-01T07:00Z checked: Zed starts once linked, and its terminal opens in the environment
- 2027-01-01T07:00Z checked: VS Code and Zed from Flathub are tried on the test PC with no setting changed
- 2027-01-01T07:00Z done

## Result

A linked editor's own terminal opens in the environment, in the project's folder, with nothing to set up. Tried on the test PC with image 37: VS Code and Zed from Flathub, and a test on the image covers a linked app, an unlinked one and Developer Mode off.
