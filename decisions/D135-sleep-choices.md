---
id: D135
title: "Sleep and power: the targets, the key in memory during sleep, a closed lid sleeps, power fixes in our kernel"
status: decided
date: 2026-12-14
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D165, D427]
specs:
  - specs/22-sleep-and-power.md
---

# D135: Sleep and power: the targets, the key in memory during sleep, a closed lid sleeps, power fixes in our kernel

Five of the choices in the sleep and power plan are settled. The ten promises are accepted as targets. A user's folder key stays in memory during ordinary sleep. A closed lid always sleeps. Our kernel may carry small power fixes that are on their way upstream. A list of machines certified for sleep will be published, as part of a wider certification programme ([D136](D136-certified-for-rouge.md)).

**Status:** decided on 2026-12-14 by the owner, answering questions 1, 3, 4, 7, 8 and 9 of [22-sleep-and-power.md](../specs/22-sleep-and-power.md) section 9. Question 2 (hibernation) was still open at that date; on 2026-12-17 the owner decided that hibernation and swap on disk are needed ([D165](D165-disk-swap-and-hibernation.md)), how and when being open.

## Context

Sleep and power management on laptops are paramount ([D119](D119-sleep-and-power.md)). The plan in spec 22 turned that into ten measurable promises and nine choices for the owner. Two were settled earlier: the Framework 13 with the Intel Core Ultra X7 358H board is the reference machine ([D130](D130-framework-13-sleep-reference.md)). Nothing has been measured by us yet.

## What was decided, and why

1. **The promises P1 to P10 are accepted as targets**, to be revised after the first measurements. Among them: asleep within 5 seconds of closing the lid, the lock screen within 1 second of opening, at most 2.5% of the battery over 8 hours of sleep. The orchestrator recommended this; the owner agreed. The drain target is the hard one: by published reports the Framework 13 under Linux misses it by 2 to 15 times today.
2. **A user's folder key stays in memory during ordinary sleep.** macOS, Windows and ChromeOS do the same; it is what allows waking at once and unlocking with a fingerprint ([D120](D120-tpm-bound-user-folders.md)). The orchestrator's recommendation, accepted. A stricter per-user option remains possible later and is not decided.
3. **A closed lid always sleeps.** The owner's words: "Always sleep, but we will probably expose a setting at some point to be able to exclude some specific agents." This is stricter than the orchestrator's recommendation, which kept agents running with the lid closed on mains power when the user had asked for it. The setting the owner mentions is not designed and not promised for the first version.
4. **Our kernel may carry small hardware power fixes that are on their way upstream**, each with a link to its upstream submission and an end date, and nothing in the security chain. The orchestrator's recommendation, accepted. The owner tied it to a wider question, how hardware support is organised across machines, which is open as Q126.
5. **A list of certified machines will be published.** The owner folded this into a certification programme for hardware as a whole (D136).
6. **Measurement equipment is approved in principle and not bought now.** The owner: "we'll get to this. But it might be a while. Maybe we'll just use a smart plug + run it without battery or something." Until there is a rig, the drain target cannot be measured to the precision spec 22 asks for.

## What it costs

- With the key in memory, a machine taken while asleep is protected by the lock screen and the kernel, not by encryption at rest. Accepted, as on the other platforms.
- A closed lid stops agents. Long agent runs need the lid open or a desktop machine until the setting exists.
- Each carried kernel fix is work at every kernel bump.

## Still open

- Hibernation (question 2): the owner asked in which cases it is needed and why our system cannot support it; answered in conversation, not yet decided.

## Related

- [D119](D119-sleep-and-power.md), [D130](D130-framework-13-sleep-reference.md), [D136](D136-certified-for-rouge.md).
