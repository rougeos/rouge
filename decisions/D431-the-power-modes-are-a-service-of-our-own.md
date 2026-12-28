---
id: D431
title: The power modes are a small service of our own
status: decided
date: 2026-12-26
decided_by: orchestrator
supersedes: []
superseded_by: []
refined_by: []
refines: []
specs:
  - specs/22-sleep-and-power.md
---

# D431: The power modes are a small service of our own

Power saver, balanced and performance come from a small service that is part of this repository. It takes the place of power-profiles-daemon, the program most Linux desktops use. Other programs notice nothing: the service answers under the same name and in the same words.

**Status:** decided on 2026-12-26 by the coordinator of the base system. It follows a question of the owner's, 2026-12-26: "Does it really make sense to use that program as base or should we do a rewrite inspired by it (clean room) like we did for sound?"

## Context

Two changes were waiting. A laptop without a fan has two modes and not three, and the program refuses such a computer. And while a computer is plugged in, its processor slows down between two frames, so that the next frame takes longer; leaning a little more to speed repairs that.

Both changes are inside the program. It is under the GPL, and this repository holds no GPL files ([D122](D122-mit-license.md)), so they could not lie here as patches.

We use a small part of it: three settings and four words of its interface. The rest was already switched off in our image.

## Options

1. **A small service of our own** (chosen).
2. **A fork of the program in a repository of its own.** The smallest change today. We would carry about 6,200 lines of which we use a small part, in a repository that has to follow the original.
3. **A second program beside the first,** which only leans the processor. It was built and tried. It is larger than the whole service, and two programs that write the same setting can overwrite each other.
4. **Leave it.** Laptops without a fan would have no power modes.

## Why this one

The part we need is small, and both changes are inside it. With a service of our own they are a few lines each, and so is the next one.

It is written from the kernel's public documentation, the public description of the interface, and what the old program does when seen from outside. Whoever wrote it did not read the old program's source.

## What it costs

- A computer whose modes work in an unusual way is ours to support now. The old program knows some that we have not seen.
- Three things of the old program are gone: an app holding a mode for a time, its extra actions, and its former name. Our image had already switched the first two off.
- When it was decided it had been tried on files made to look like a computer's and in a virtual machine, not yet on a real computer. What was tried since is in `os/docs/power-modes.md`.

## Links

- [22-sleep-and-power.md](../specs/22-sleep-and-power.md)
- `os/docs/power-modes.md`
