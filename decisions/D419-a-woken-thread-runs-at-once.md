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

**Status:** decided on 2026-12-25 by the coordinator of the base system, to carry out the owner's D182: the compositor and our interface come first, so that they feel responsive at all times. The kernel's half is in the image for x86_64. The compositor's half is the desktop's to build. aarch64 follows once it is measured on a Mac.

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

## What would change it

If a machine turns up on which the two settings do not hold the target, the real-time design is the fallback. The kernel's setting can be changed with an update, like any other file of the system.

## Links

- [spec 34, section 9](../specs/34-session.md)
