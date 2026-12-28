---
id: D182
title: The compositor and our own interface always come first for the machine's time; a game mode may be needed
status: decided
date: 2026-12-21
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D419, D441]
refines: [D86]
specs:
  - specs/00-vision.md
  - specs/32-guarantees-base-system.md
---

# D182: The compositor and our own interface always come first for the machine's time; a game mode may be needed

When the scheduler is tuned, the compositor and our own interface (the quick launcher and the like) are always given priority, so that they feel responsive at all times, whatever else the machine is doing. Some sort of game mode may also be needed.

**Status:** decided on 2026-12-21 by the owner, as a goal for future scheduler tuning. Not designed; what exists today is one setting (below). The game mode is a possibility the owner named, not a decision to build one ([Q169](../specs/open-questions.md)).

## The decision, in the owner's words

> "Goals for future scheduler tuning: always give priority to the compositor and our UI (quickl launcher, and so on) so that they feel responsive at all times."

> "We might also need some sort of game mode."

## Why

The owner gave the goal, responsiveness at all times, and no further reason. It makes one case of an earlier principle concrete: the desktop always takes priority, and when an app and the desktop compete for the machine's resources the desktop wins ([D86](D086-the-desktop-always-takes-priority.md)). It also fits two other things already decided: the way back to the desktop always works and a user can never get stuck in an app ([D084](D084-the-way-back-to-the-desktop-always-works.md)), which a starved compositor would break in practice; and a launcher designed for speed before anything else ([D174](D174-quick-launcher-with-fast-search.md)).

## Options considered

None were compared; the owner stated the goal.

## What exists today

One setting, in the image since the memory work (spec 32, section 2): the session's own services, the compositor and the shell among them, run in a group (`session.slice`) that gets ten times the processor share of the group apps run in (`CPUWeight` 1000 against 100, and 30 for deferred background work). It shares the processor under load; it does not bound a delay. Measured then in a VM with a light stand-in for the compositor and eight busy loops in an app on four processors: a worst delay of 8 ms at weight 1000 and 9 ms at weight 100 (the figures are in the setting's own comment, `os/files/memory/session.slice.conf`), so the setting was not shown to matter, and what a busy compositor needs was left for the desktop to measure. Memory protection for that group and an I/O weight were left off for the reasons written beside the setting.

## What it costs, and what is not known

The orchestrator's observations, none decided.

- **A share is not a deadline.** What a person feels is a frame that arrives late or a panel that opens late, and both are delays, not shares. The levers that act on delay are different ones: a low-latency or real-time class for the compositor's frame thread (the service that grants it on request, rtkit, is listed in spec 34 as not in the image), the kernel scheduler's own settings, or a scheduling policy loaded into the kernel. Whether our kernel is built for the last one has not been checked.
- **The processor is rarely what makes a desktop stall.** In the measurements of spec 32 (section 2.2.2) the stand-in's worst delay under memory pressure was 48 to 150 ms, against 8 to 9 ms with busy processors. Heavy disk writes were not measured, and are the other usual cause. "Responsive at all times" therefore also means the compositor's and the launcher's memory staying in memory, and their reads not waiting behind an app's writes. Both need figures from the real desktop that do not exist yet.
- **"Our UI" crosses two groups.** The compositor and the shell are session services. The launcher is part of the shell; other first-party apps run where every app runs. Whether an app of ours gets more than another app, or whether the app the person is using gets more than the ones they are not, is not decided, and the second is the more defensible rule.
- **Priority must not become a way in.** A real-time compositor that loops can freeze the machine it was meant to keep responsive; whatever class it gets needs a limit and a watchdog. And no ordinary app may be able to claim the compositor's priority for itself.
- **A game mode pulls the other way.** A game wants the processor and the graphics card for itself, and the compositor out of its way (its picture straight to the screen, variable refresh, tearing allowed if the player asks). The compositor still has to come first for the things that must always work: the way back to the desktop, and a volume or brightness key. What a game mode would change (which other work is paused or slowed, the power profile, notifications held, how it is entered and left, and whether a game inside a container is seen as one) is Q169, with the desktop's coordinator.
- **To measure before choosing anything:** on the lab desktop, under a processor-bound load, memory pressure and heavy disk writes: the compositor's missed frames, the delay from input to picture, and the time for the launcher to open. It belongs with the weekly performance review and with the stress-test agents ([D163](D163-continuous-improvement-agents.md)).

## Links

- The vision: [specs/00-vision.md](../specs/00-vision.md).
- The session's groups and what was measured: [specs/32-guarantees-base-system.md](../specs/32-guarantees-base-system.md), section 2.
- Open design: tracker Q169; board task T274.
