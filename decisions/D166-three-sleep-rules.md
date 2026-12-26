---
id: D166
title: "Three sleep rules from the lab desktop: a wake list, back to sleep after an idle wake, a mark before each sleep"
status: decided
date: 2026-12-17
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D430]
refines: [D119]
specs:
  - specs/22-sleep-and-power.md
---

# D166: Three sleep rules from the lab desktop

Three rules become part of the sleep design. Only a short list of devices may wake the machine. A wake that nobody follows up goes back to sleep. The OS writes a mark to disk before each sleep and clears it after waking, so that a machine that never came back is counted.

**Status:** decided on 2026-12-17 by the owner, in the task board's inbox (task T053). Designed in outline; not built (board task T090).

## The decision

The question put to the owner, as asked:

> "Three sleep rules proposed from what the lab desktop showed (spec 22, section 12.3). (1) Only a short list of devices may wake the machine: keyboard, power button, lid, and the network card only where the user asked for it. Everything else loses the right. Why: a USB device woke the lab machine 14 minutes into a sleep with no key pressed. (2) A wake that nobody follows up goes back to sleep after a short time, except while an agent that may keep the machine awake is running. Why: after that stray wake the machine sat awake at 39 W. (3) The OS writes a small 'going to sleep' mark to disk before each sleep and clears it after waking, so that a machine that never came back is counted at the next start-up and can be reported (D138). Cost: one small write per sleep. Adopt them as the design?"

The owner's answer: "Yes, all three".

## The problem and context

Sleep is the one thing the project does not compromise on ([D119](D119-sleep-and-power.md)). The first long sleep tests on real hardware, on the lab desktop in December 2026, showed three things that the design did not yet cover ([22-sleep-and-power.md](../specs/22-sleep-and-power.md), section 12):

- A one-hour sleep ended after 14 minutes, because a USB device (the lab's remote keyboard) woke the machine with no key sent. Any device that holds the right to wake can use it at any time.
- After that wake the machine stayed awake, drawing about 39 W, because nothing put it back to sleep.
- Two sleeps out of 90 never came back, and left no record at all: nothing told the next start-up that the last sleep had failed.

## The options that were considered

The owner was offered three answers: all three rules; rules 1 and 3 now, with rule 2 decided later together with the agent work (because its exception concerns agents that may keep the machine awake); or not yet. The orchestrator recommended all three. The owner chose all three and gave no further reason.

## What it costs, and what is left open

- **Rule 1** takes the right to wake away from devices that have it by default on Linux (many USB devices, some network cards). A user who wants a mouse to wake a desktop has to be able to say so; the list is set per machine profile, and how a user changes it is not designed.
- **Rule 2** needs a time limit and its exceptions: a running agent that is allowed to keep the machine awake ([D135](D135-sleep-choices.md)), a wake for the network that the user asked for. Neither is chosen.
- **Rule 3** costs one small synchronous write per sleep. It names no device; it only makes the failure countable, for the error reporting of [D138](D138-telemetry-and-error-reporting.md).

## Links

- The measurements and the rules: [specs/22-sleep-and-power.md](../specs/22-sleep-and-power.md), sections 12.1 to 12.3.
- Board tasks: T053 (the measurements and the question), T090 (building the rules).
