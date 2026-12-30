---
id: T2670
title: Hibernation: which way to it
status: queued
owner: os-coordinator
area: os
created: 2026-12-30
updated: 2026-12-30T00:54Z
blocked: waiting for the owner's answer
waiting: the owner
parent: T086
priority: high
---

## Goal

The owner decided that Rouge gets hibernation (D165) and asked on 29 December that work on it goes on, on the Mac too.

Hibernation writes the memory to the disk and turns the computer off. Linux refuses that while our protection of the start is on, and the work that would allow it is not finished.

This task holds the choice of the way (Q115). The building is T086.

## Choice

Which way do we take to hibernation?

Hibernation saves your open work to the disk and turns the computer off, so that a laptop loses nothing in a bag for a week.

**What stands in the way.** Linux refuses it while our protection of the start is on, because the saved memory could be changed on the disk. Two groups work on a safe form. Neither is finished, neither is in Linux, and there is no date. We read both on 29 December.

**What we do in any case**
- A laptop with an empty battery turns itself off cleanly, also when it sleeps. Today it just stops. This has begun (T2671).
- Swap on the disk, encrypted. This has begun too (T086).
- The Mac work tries whether the M1 bears hibernation at all.

**What the way decides** is how soon, and how much unfinished security code we carry.

The whole reading: specs/22-sleep-and-power.md, section 5.1.

1. Build all of our side now, and add Linux's part when it is accepted there. No date, and nothing unfinished on people's computers
2. The same, and we also test the leading work on our computers and report in public, which may bring it sooner. It makes the project visible there
3. Add the leading work to our own Linux now: some months, with about 3,200 lines that nobody has finished checking, in the part that protects the start
4. Add the smaller work now: 1,700 lines, it encrypts by itself, but nobody has answered its author in more than three months

Lean: 1

## Done when

- [ ] The owner has chosen the way, and it is recorded
- [ ] The order of building in spec 22, section 5.1, is in tasks

## Log

- 2026-12-30T00:26Z asked: Which way do we take to hibernation? Hibernation saves your open work to the disk and turns the computer off, so that a laptop loses nothing in a bag for a week. **What stands in the way.** Linux refuses it while our protection of the start is on, because the saved memory could be changed on the disk. Two groups work on a safe form. Neither is finished, neither is in Linux, and there is no date. We read both on 29 December. **What we do in any case** - A laptop with an empty battery turns itself off cleanly, also when it sleeps. Today it just stops. This has begun (T2671). - Swap on the disk, encrypted. This has begun too (T086). - The Mac work tries whether the M1 bears hibernation at all. **What the way decides** is how soon, and how much unfinished security code we carry. The whole reading: specs/22-sleep-and-power.md, section 5.1. (1: Build all of our side now, and add Linux's part when it is accepted there. No date, and nothing unfinished on people's computers; 2: The same, and we also test the leading work on our computers and report in public, which may bring it sooner. It makes the project visible there; 3: Add the leading work to our own Linux now: some months, with about 3,200 lines that nobody has finished checking, in the part that protects the start; 4: Add the smaller work now: 1,700 lines, it encrypts by itself, but nobody has answered its author in more than three months)
- 2026-12-30T00:54Z priority: high
