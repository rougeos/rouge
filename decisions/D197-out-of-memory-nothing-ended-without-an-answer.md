---
id: D197
title: When memory runs out, agents and development environments are paused and listed with the apps, and everything stays paused until the person answers
status: decided
date: 2026-12-21
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D199]
refines: [D173, D086]
specs:
  - specs/32-guarantees-base-system.md
---

# D197: Out of memory: nothing is ended without an answer

When memory runs out and apps are paused ([D173](D173-how-the-guarantees-are-kept-eight-choices.md)), agents and development environments are paused with them and listed by name in the same dialog. If nobody answers the dialog, everything stays paused until someone does.

**Status:** decided on 2026-12-21 by the owner, answering task T114. A third question put with these two, about virtual input devices, was not decided then: the owner asked a question back, it was put again, and it is decided in [D199](D199-virtual-input-devices-stay-with-their-app.md).

## The decision, in the owner's words

D173 settled that "we pause apps and open a dialog to ask the user what to kill, like on macOS". Two cases were left and were put to the owner with the coordinator's lean for each:

- **N1.** Agents and development environments have no window. The lean: "They are paused with the apps and listed in the same dialog, by name, so you choose; nothing is ended without asking."
- **N2.** Nobody answers the dialog (the person is away, the screen is locked). The lean: "Apps stay paused until you answer: nothing is lost, and the kernel's own last resort stays underneath. The alternative ends the biggest app after a deadline, which can lose work."

The owner's answer:

> "N1. Yes. N2: Yes."

## Options considered

For things with no window: paused and listed with the apps (chosen); left running inside their own memory limits, so that an environment that runs out is handled inside it and never counts toward the dialog; paused, and ended first without asking.

For a dialog nobody answers: paused until answered, with the kernel's out-of-memory killer underneath (chosen); the app using the most memory ended after a deadline, and the person told; everything resumed after a deadline, the kernel left to decide.

## Why

The reasons are the ones in the leans the owner said yes to, and they are the coordinator's words: nothing is ended without asking, and waiting loses nothing, where a deadline can lose work. The owner added none.

## What it costs

- **A machine left alone under memory pressure stops.** Music, a download, a build in a development environment and an agent's task all wait, for hours if nobody is there. An agent that was meant to work unattended does not, from the moment memory runs out.
- **The dialog must be answerable where the person is**: at the lock screen at least, or the machine looks hung. That is the desktop's to design.
- **The kernel's own last resort is still there**: if memory runs out completely while everything is paused, the kernel ends a process without asking. The guarantee is that no part of ours chooses; it is not that nothing can ever be ended.
- **An agent or an environment needs a name a person recognises** in the dialog, which the "who is this" work provides for apps and must provide for them too.

## Links

- The eight choices this follows: [D173](D173-how-the-guarantees-are-kept-eight-choices.md). The guarantee: D86 in the tracker.
- The detail: [specs/32-guarantees-base-system.md](../specs/32-guarantees-base-system.md), sections 2.2 and 7.
- Board task T114.
