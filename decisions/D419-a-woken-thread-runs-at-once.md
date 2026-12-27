---
id: D419
title: A thread that wakes runs at once, so the desktop needs no real-time priority
status: decided
date: 2026-12-25
decided_by: orchestrator
supersedes: []
superseded_by: []
refined_by: []
refines: [D182]
specs:
  - specs/34-session.md
---

# D419: A thread that wakes runs at once, so the desktop needs no real-time priority

The kernel is started with `preempt=full`, and the compositor's drawing thread asks for a short time slice. Together they keep the desktop on time while every processor is busy. The drawing thread gets no real-time priority.

**Status:** decided on 2026-12-25 by the coordinator of the base system, to carry out the owner's D182: the compositor and our interface come first, so that they feel responsive at all times. The kernel's half is in the image for x86_64 since that day, and for aarch64 since 2026-12-26, after it was measured on a Mac. The compositor and our apps ask for their short slices since 2026-12-25.

## Context

The desktop should draw 120 frames a second without a miss, also while a program is being compiled or a video converted. One thread of the compositor draws every frame. It wakes, works for a millisecond or two and sleeps again.

With the Linux kernel's present default ("lazy" preemption), an ordinary thread that wakes on a busy processor waits until the kernel's next tick. That is a millisecond on our PCs and four on the Mac's kernel, out of the eight that a frame has. We set the target at half a millisecond in 99 of 100 frames, and measured that it was missed whenever every core was busy.

## Options

1. **A real-time priority for the one thread.** It holds the target under every load. But a real-time thread that loops can take a processor for good. So it needs limits, a handler that gives the priority back, a watch on its own share and care that no program inherits it. We wrote that design. An outside review found ten points to settle in it, and advised trying the kernel's own setting first.
2. **A better ordinary priority (nice), with `preempt=full`.** Did not hold the target.
3. **`preempt=full` and a short time slice** (chosen). A program asks for the slice itself and needs no privilege for it.
4. **`preempt=full` alone, or the slice alone.** Neither holds the target.

## Why this one

- It holds the target under the three loads that failed before, also with only two processors left.
- It cannot stop a computer: the thread runs sooner, and gets no larger share than any other.
- It is one word on the kernel's command line and one value in a call the compositor already makes. No kernel is built anew.
- An app's own drawing thread can ask for the same.

## What it costs

Measured on one PC, in alternating starts: computing, programs that wake each other, taking fresh memory and the power drawn at rest are the same as before. Starting very many tiny programs is 4 to 7 % slower. We accept that for a desktop that does not stutter.

The kernel's makers chose "lazy" as the default to win back some throughput on busy servers. We give that part up.

## On ARM

On a Mac the two settings were not enough. The thread still waited too long under two loads of three.

The reason was a third difference between the kernels. On x86_64 Linux ends a thread's turn exactly when it is over. On aarch64 it is only looked at when the clock ticks, and there that is up to four milliseconds later. So a thread with a short slice could still wait for one with a long turn.

Linux has the exact way on aarch64 too, but switched off, with no option for it and no word on the command line. We tried it on the laptop, off, on and off again in one session, with every core computing and with many short programs. With it, the target is met under both loads; without it, both miss. The third load, large writes, was left out, because that laptop had its disk over the network. Our own ARM image, for other computers, has the same change and has run only in virtual machines. No kind of work we count became measurably slower, and the laptop at rest draws the same power.

Our build therefore changes that one default for the ARM kernels. The other way was a kernel that ticks four times as often. It would make the wait shorter and not end the turn on time, and a processor at work would be interrupted more often.

The step stops the build if Linux moves the line or switches it on by itself. Then we drop it.

## What would change it

If a machine turns up on which the two settings do not hold the target, the real-time design is the fallback. The kernel's setting can be changed with an update, like any other file of the system.

## Links

- [spec 34, section 9](../specs/34-session.md)
