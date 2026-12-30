---
id: D482
title: The screen reader itself runs in setup and in the installer, and sign-in remembers that it was on
status: decided
date: 2026-12-30
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D478]
specs:
  - specs/02-desktop-environment.md
---

# D482: The screen reader runs in setup, and sign-in remembers it

The system's screen reader, Orca, runs in the first setup of a computer and in the installer on the stick, once its keys are pressed. The sign-in screen speaks by itself after a restart if the reader was last left on.

**Status:** decided on 2026-12-30 by the owner, answering task T2603. Not built yet (T2709, T2710).

## Context

D478 said that the setup, sign-in and locked screens speak for themselves, with sentences of our own and without the reader. For the locked screen and sign-in that is enough: they show a name, a field and a few messages.

Setup and the installer are different. They are forms of many pages, with lists, text fields and choices, and a person has to be able to go back and hear a thing again. That is what a reader is made for.

After a restart nobody is signed in, so the reader's setting of a person is not known yet. A person who cannot see would have to press the keys each time, without hearing whether they worked.

## The options

1. **The reader itself in setup and the installer, and sign-in remembers** (chosen).
2. Sentences of our own on every screen, setup and the installer too.

## Why

- Setup and the installer hold nobody's data yet, so the reason for keeping the reader away from the locked screen does not hold there.
- Sentences of our own for every page would be a second, poorer reader to write and to keep right.
- The Mac and Windows have a setting for a reader at sign-in, for everybody on the computer, which somebody has to find and turn on first. Remembering it needs no setting.

## What it means

- The locked screen and sign-in keep sentences of their own, as in D478. The reader never starts there.
- What is remembered is one yes or no for the whole computer, with nobody's name. The last press of the keys counts, wherever it was made, and it is told at that moment, so that a power cut loses nothing. Signing in or out changes nothing.
- No app can change it.
- A reader left on at the end of setup counts, so the first sign-in speaks.
- A password typed in setup is never spoken, as everywhere.

How it is remembered was worked out between the coordinators of the desktop and of the base on 2026-12-30.

## What it costs, and what is accepted

- The installer's stick has to be able to start the reader and the accessibility bus without a person's service manager. The base adds a way for it (T2711).
- About 65 MB of memory while the reader runs, by the base's figure; it is to be measured on a computer with 1 GB.
- On a shared computer sign-in speaks to everybody after one person has left the reader on. Pressing the keys turns it off.
- The known gap of D478 stays: what comes before the system has started, such as the question for a recovery key, has no voice in version 1.

## Links

- [02-desktop-environment.md](../specs/02-desktop-environment.md)
- [D478](D478-a-screen-reader-in-the-first-release.md)
- Tasks T2603, T2709 and T2710 (the desktop), T2711 and T2712 (the base)
