---
id: T042
title: Rebase the renderer fork on upstream (first weekly rebase)
status: queued
owner: kit coordinator
area: kit
created: 2026-12-17
updated: 2026-12-17T22:37Z
---

## Goal

The owner (2026-12-16): "Let's make a note to rebase on upstream UI framework at least once a week so that we don't fall behind." (D67, refined.)

On that day the fork's 19 commits sat on an upstream commit of 2026-12-15 and upstream was 1066 commits past it.

The first rebase, following kit/patches/rune/README.md: a new dated branch of the fork with our patches on upstream's head, each patch fixed or dropped with a note, the pin moved, the full suites on Linux and the canvas on macOS.

It starts once the renderer changes in flight have landed (the sidebar batch, the glide, T040), so that nothing is rebased twice. The next one is due a week after this one lands.

## Done when

- [ ] A dated branch of the fork with our patches on upstream's head; patches upstream made unnecessary dropped, each with a note.
- [ ] The pin moved; full suites pass on Linux; the canvas checked on the owner's Mac.
- [ ] The patch notes' upstream base updated; the next weekly rebase created as a task.
- [ ] Checked by the coordinator and on main.

## Log

- 2026-12-17T22:37Z coordinator: for the rebase: the fork's vendored accessibility crates (the three adapters and, since 2026-12-17, the consumer) are carried as published, which is without licence files;
  - add AccessKit's licence texts (MIT OR Apache-2.0) to them in the fork.
