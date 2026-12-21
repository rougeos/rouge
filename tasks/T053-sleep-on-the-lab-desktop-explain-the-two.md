---
id: T053
title: Sleep on the lab desktop: explain the two hangs
status: done
owner: os coordinator
area: os
created: 2026-12-17
updated: 2026-12-17T22:07Z
---

## Goal

Sleep works on the lab desktop, but 2 of 102 sleeps hung with no evidence, both on the open-source graphics driver and before the suspend watchdog kernel (specs/22-sleep-and-power.md section 12).

Find the cause, or show the hangs are gone, with tests of a few minutes at a time.

## Choice

Three sleep rules proposed from what the lab desktop showed (spec 22, section 12.3).

(1) Only a short list of devices may wake the machine: keyboard, power button, lid, and the network card only where the user asked for it. Everything else loses the right.

Why: a USB device woke the lab machine 14 minutes into a sleep with no key pressed.

(2) A wake that nobody follows up goes back to sleep after a short time, except while an agent that may keep the machine awake is running. Why: after that stray wake the machine sat awake at 39 W.

(3) The OS writes a small 'going to sleep' mark to disk before each sleep and clears it after waking, so that a machine that never came back is counted at the next start-up and can be reported (D138).

Cost: one small write per sleep. Adopt them as the design?

1. Yes, all three
2. Yes to 1 and 3; decide 2 with the agent work
3. Not yet; discuss first

Lean: 1

## Answer

- 2026-12-17T22:04Z option 1: Yes, all three

## Done when

- [x] Sleep tests with Nvidia's driver and the watchdog kernel, enough cycles to compare with the open-source driver
- [ ] A hang, if one happens again, leaves a record naming the device
- [x] The three sleep proposals of spec 22 section 12.3 put to the owner

## Log

- 2026-12-17T07:11Z With main's image (Nvidia's driver and the suspend watchdog kernel together): 12 of 12 sleeps came back, 7.4 to 7.8 W asleep, no driver error, nothing in the crash store.
  - With the earlier run that makes 24 of 24 on Nvidia's driver.
  - Still too few to say the hangs are gone: at the rate seen with the open-source driver (2 in 90), 24 clean sleeps happen more than half the time by chance;
  - about 130 clean ones are needed to be 95% sure. Continuing in batches of 12 (five minutes each) while nobody else needs the machine
- 2026-12-17T07:29Z Two more batches: 36 of 36 since this boot, 48 of 48 on Nvidia's driver in all. No driver error, nothing in the crash store. Continuing
- 2026-12-17T08:04Z Four more batches: 84 of 84 since this boot, 96 of 96 on Nvidia's driver in all (84 of them with the suspend watchdog kernel). No driver error, nothing in the crash store.
  - Three more batches bring it to 132, the count at which a clean run is about 95% unlikely at the old rate of 2 in 90
- 2026-12-17T08:30Z Final count: 132 of 132 sleeps came back on Nvidia's driver (120 in one boot with the watchdog kernel), against 88 of 90 on the open-source driver.
  - At the old rate that happens about one time in twenty, so the hangs very probably belong to the open-source driver on this card. No hang happened, so there is still no record naming a device.
  - Written into spec 22 section 12.4a and the tracker
- 2026-12-17T08:30Z checked: Sleep tests with Nvidia's driver and the watchdog kernel, enough cycles to compare with the open-source driver
- 2026-12-17T08:31Z asked: Three sleep rules proposed from what the lab desktop showed (spec 22, section 12.3).
  - (1) Only a short list of devices may wake the machine: keyboard, power button, lid, and the network card only where the user asked for it. Everything else loses the right.
  - Why: a USB device woke the lab machine 14 minutes into a sleep with no key pressed.
  - (2) A wake that nobody follows up goes back to sleep after a short time, except while an agent that may keep the machine awake is running. Why: after that stray wake the machine sat awake at 39 W.
  - (3) The OS writes a small 'going to sleep' mark to disk before each sleep and clears it after waking, so that a machine that never came back is counted at the next start-up and can be reported (D138).
  - Cost: one small write per sleep. Adopt them as the design?
  - (1: Yes, all three; 2: Yes to 1 and 3; decide 2 with the agent work; 3: Not yet; discuss first)
- 2026-12-17T08:31Z checked: The three sleep proposals of spec 22 section 12.3 put to the owner
- 2026-12-17T22:04Z answered: option 1 (Yes, all three)
- 2026-12-17T22:07Z The owner adopted all three sleep rules (D166, 2026-12-17). Building them is T090.
  - The one item left here, a record naming the device if a hang happens again, cannot be made to happen: the watchdog kernel is in place and 132 of 132 sleeps on Nvidia's driver came back, so there has been nothing to record.
  - Closed with that item open; a hang seen later reopens the question under Q140
- 2026-12-17T22:07Z done
