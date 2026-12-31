---
id: T2716
title: External disks: the desktop asks whether to use a new drive
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-30T03:59Z
blocked: Waits for the disk service's interface (T2715).
parent: T2031
---

## Goal

A drive that is plugged in for the first time asks each person once: "Do you want to use this drive?" After a yes it opens by itself from then on.

The owner decided this in D569 (T2332). The desktop draws the question; the disk service (T2715) keeps the answer and opens the drive.

## Done when

- [ ] The question comes only on an unlocked screen, with the name the drive's maker gave it, and nothing is read from the drive before the yes
- [ ] A drive plugged in while the screen is locked asks after the unlock, and one pulled out takes its question away
- [ ] The owner has seen the look and said it is right
- [ ] Read by both outside harnesses

## Log

- 2026-12-30T03:54Z blocked: Waits for the disk service's interface (T2715).
- 2026-12-30T03:59Z Asked for by Apps (T2036, D569): beside the question, our client hands Files and Settings two things of the disk service (T2715).
  - The list of drives this person said yes to.
  - Forget this drive: the question comes again at the next plug-in; folders that apps were given stay as they are.
