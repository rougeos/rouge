---
id: T3117
title: Apps: six checks that nothing runs, each made a part or taken away
status: queued
owner: apps-coordinator
area: apps
created: 2027-01-01
updated: 2027-01-01T21:13Z
parent: T3114
---

## Goal

These checks are in the repository and no suite or workflow starts them, so a fault in what they cover goes unseen. Found while Task Manager's check was looked at (T3114).

- apps/settings/test/provider/search.test.mjs: the search in Settings follows the rows an app brings.
- apps/settings/test/provider/trial.test.mjs: the switch of such a row, and a refused change.
- apps/settings/test/provider/check.sh with check.py: the same in a window, with the keyboard.
- apps/settings/test/flatpak/run.sh with trial.py: a signed test app is installed, updated, rolled back and removed, offline.
- apps/onboarding/test/focus/walk.py: the first setup with the keyboard alone.
- apps/files/test/open.py: a document opened from Files reaches the right app.

For each: does it still pass, and is what it covers checked elsewhere by now? Then it becomes a part, or it goes. The first two are node tests in a folder that the package's test command does not reach.

## Done when

- [ ] Each of the six runs in a suite on both processors, or is removed with the reason in the log
- [ ] A test file under apps that no suite reaches makes a check red
