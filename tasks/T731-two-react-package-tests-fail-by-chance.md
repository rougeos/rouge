---
id: T731
title: Two React package tests fail by chance on a busy machine
status: in-progress
owner: t298-bar-pictures
area: kit
created: 2026-12-23
updated: 2026-12-23T10:41Z
---

## Goal

Two of the React package's own tests fail now and then on a busy machine, on main.

- The strict-mode cases of early-close.test.mjs: 17 of 120 runs at a load of about 50, the close is asked where nothing should be asked.
- A collection case of release.test.mjs, more rarely.

A test that fails by chance costs a whole run each time it does. Either the test waits for a moment and not for an event, or the framework really asks a window to close in strict mode when it should not. Which one it is comes first.

## Done when

- [ ] It is known whether the fault is the test's or the framework's, shown by a run that fails on purpose
- [ ] Both tests pass 200 of 200 under load, with no timer added as a wait

## Log

- 2026-12-23T10:41Z started
