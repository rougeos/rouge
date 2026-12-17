---
id: T099
title: CI: compile the macOS build of the native module on every run
status: queued
owner: kit coordinator
area: kit
created: 2026-12-17
updated: 2026-12-17T22:26Z
---

## Goal

Nothing compiles kit's macOS code before it lands: the workflow builds Linux only, and agents may not build on the owner's Mac, so a change to a macOS-only branch of the backend is first compiled when the coordinator rebuilds the owner's canvas, after stopping it (found 2026-12-17 with the scrolling default, whose macOS branch was reviewed by eye only). Add a job on a hosted macOS runner that type-checks or builds the native module for macOS.

## Done when

- [ ] A macOS job in kit.yml that fails when the macOS module does not compile, with its time measured.
- [ ] kit/docs/ci.md says what it covers and what it does not (nothing is run or drawn there).
- [ ] Checked by the coordinator and on main.
