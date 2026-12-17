---
id: T053
title: Sleep on the lab desktop: explain the two hangs
status: in-progress
owner: os coordinator
area: os
created: 2026-12-17
updated: 2026-12-17T08:04Z
---

## Goal

Sleep works on the lab desktop, but 2 of 102 sleeps hung with no evidence, both on the open-source graphics driver and before the suspend watchdog kernel (specs/22-sleep-and-power.md section 12). Find the cause, or show the hangs are gone, with tests of a few minutes at a time.

## Done when

- [ ] Sleep tests with Nvidia's driver and the watchdog kernel, enough cycles to compare with the open-source driver
- [ ] A hang, if one happens again, leaves a record naming the device
- [ ] The three sleep proposals of spec 22 section 12.3 put to the owner

## Log

- 2026-12-17T07:11Z With main's image (Nvidia's driver and the suspend watchdog kernel together): 12 of 12 sleeps came back, 7.4 to 7.8 W asleep, no driver error, nothing in the crash store. With the earlier run that makes 24 of 24 on Nvidia's driver. Still too few to say the hangs are gone: at the rate seen with the open-source driver (2 in 90), 24 clean sleeps happen more than half the time by chance; about 130 clean ones are needed to be 95% sure. Continuing in batches of 12 (five minutes each) while nobody else needs the machine
- 2026-12-17T07:29Z Two more batches: 36 of 36 since this boot, 48 of 48 on Nvidia's driver in all. No driver error, nothing in the crash store. Continuing
- 2026-12-17T08:04Z Four more batches: 84 of 84 since this boot, 96 of 96 on Nvidia's driver in all (84 of them with the suspend watchdog kernel). No driver error, nothing in the crash store. Three more batches bring it to 132, the count at which a clean run is about 95% unlikely at the old rate of 2 in 90
