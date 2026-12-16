---
id: D157
title: After a kernel stop the product restarts by itself and keeps a record of what happened
status: decided
date: 2026-12-16
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
specs:
  - specs/22-sleep-and-power.md
  - specs/04-state-model.md
---

# D157: After a kernel stop the product restarts by itself and keeps a record of what happened

When the kernel stops (a panic), a stuck suspend or resume included, the product restarts by itself after a few seconds instead of staying frozen, and at the next start it keeps the kernel's last log on the machine. This is what the TEST image already does; the product image gets the same.

**Status:** decided on 2026-12-16 by the owner ("Yes."). Built and tested for the TEST image; not yet in the product image.

## Context

Until now the product image halted for good on a kernel panic, until someone held the power button, and kept nothing about the cause. The work on sleep ([22-sleep-and-power.md](../specs/22-sleep-and-power.md) sections 11 and 12) added three things to the TEST image, to find two unexplained hangs on the lab desktop:

- **A suspend watchdog** in the kernel: a device that does not finish suspending or resuming within 60 seconds stops the kernel on purpose, with the device named.
- **A restart 10 seconds after any panic.**
- **A crash record:** the kernel's last log is stored by the firmware across the restart, and at the next start a service moves it to the machine's own storage (readable by root only, the newest 20, 4 MiB at most).

This was tested in a VM (integrity tests SL1 to SL3) and on the lab desktop with a deliberately stuck suspend: the machine restarted by itself and was back on the network 105 seconds later, with a record naming the cause. The question for the owner (tracker item Q154) was whether the product should behave the same.

## Options considered

- **Restart, with the watchdog and the crash record** (chosen).
- **Stay stopped,** as before. Nothing is lost that the restart would have saved, since the session is gone either way, but the machine looks dead and nothing is recorded.

## Why this option

The owner answered yes to the orchestrator's recommendation and gave no further reason. The recommendation rested on:

- **The session is lost either way.** A machine that looks dead is the worse failure, above all for a laptop that was put to sleep and never comes back.
- **The record is what lets us fix the cause,** and it is the source for error reporting ([D138](D138-telemetry-and-error-reporting.md)).
- **macOS and Windows behave this way** (recalled, not checked for this record).

## Costs and consequences accepted

- **Every panic restarts the machine,** not only the ones the watchdog causes.
- **A machine whose kernel stops at every start would restart in a loop.** A bad update is covered by the update's own fallback; a hardware fault is not. How to break such a loop is not designed.
- **The record holds kernel log lines,** which can name devices and files. It stays on the machine, readable by root only, until error reporting is designed with its own consent rules ([D138](D138-telemetry-and-error-reporting.md)).
- **Still to build:** the same settings in the product image, and telling the user at the next start that the computer restarted because of a problem.

## Links

- [22-sleep-and-power.md](../specs/22-sleep-and-power.md) sections 11 and 12: the watchdog, the tests and the lab results.
- [04-state-model.md](../specs/04-state-model.md): where the crash record and the journal are kept.
- [D138](D138-telemetry-and-error-reporting.md): telemetry and error reporting.
