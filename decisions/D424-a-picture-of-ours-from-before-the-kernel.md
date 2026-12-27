---
id: D424
title: A picture of ours is on the screen from before the kernel starts until the desktop draws
status: decided
date: 2026-12-26
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: []
specs:
  - specs/35-early-picture.md
---

# D424: A picture of ours early in start-up

When the computer starts, a picture of ours replaces the maker's logo before the kernel starts. It is shown at the full resolution the firmware gives, and stays until the desktop draws. No text is shown unless something goes wrong.

**Status:** decided on 2026-12-26 by the owner, answering task T217 with the first of three options, as recommended. It is built with a plain placeholder. The owner gives the real picture later.

## Context

Most PCs show the maker's logo, then text or a black screen, then the desktop. The owner asked on 2026-12-18 what could be done: "it would be nice to have full resolution video earlier on than most PCs do. macOS on macs is able to display a full resolution Apple Logo very early in the boot process. Let's investigate what we can do."

The study found that the firmware of a normal PC already gives the screen's own resolution. What was missing was a picture of ours, and a way to keep it. A trial on a desktop PC with an Nvidia card showed the picture staying until the compositor took the screen.

## The options

1. Build it now with a plain placeholder. Chosen.
2. Build it once there is a picture.
3. Not now.

For the way it is done, the study also weighed a splash program in the first stage of start-up, a small drawing program of our own, the kernel's own logo and keeping the maker's logo ([spec 35](../specs/35-early-picture.md), "Options, ranked").

## Why

The owner wants the start to look as it does on a Mac. The owner took the recommended option and gave no further reason.

The way chosen adds no program and no time to start-up. The picture is part of the signed start file, so it is signed and measured with it.

## Costs and consequences accepted

- The start file grows by less than 1 MB.
- One option of the kernel changes, for every image: its text console takes the screen only when there is text to show.
- The product images start with three more options that keep ordinary messages off the screen. The images we test with keep their text.
- The picture is never scaled. It looks smaller on a screen with more pixels.
- A change of the picture is an update of the system.
- One short black moment is left when the desktop takes the screen. Closing it is the desktop's work.

## Links

- [specs/35-early-picture.md](../specs/35-early-picture.md): the study, the trial and what is built
- Task T217
