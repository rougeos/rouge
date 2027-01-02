---
id: T3204
title: Display: sizes that real screens have, and 1440x900 as the default on the M1 Air
status: queued
owner: kit-coordinator
area: kit
created: 2027-01-02
updated: 2027-01-02T07:46Z
parent: T2901
---

## Goal

The M1 Air's display is 1440x900 from the first start, for everybody, and Settings has a list of such sizes to offer.

The owner, 2027-01-02, answering T2901: "for now, let's design our settings around shrink, with each size matching a real world resolution that we then shrink to the physical display." And: "I haven't fully decided between exact scaling vs shrink, so let's keep both possible".

- The list of sizes, by the screen's shape
- The default on the M1 Air
- The locked screen, which is drawn for a size slightly off and then scaled

The page in Settings itself is designed in T372. Recorded as D285.

## Done when

- [ ] A screen is offered a short list of sizes, from larger text to more space, each a resolution real screens have and of the screen's own shape; the compositor gives the list and Settings can read it
- [ ] With nothing chosen, the M1 Air's panel is exactly 1440x900 in every account and at the sign-in window; every other screen keeps the default it has
- [ ] The locked screen is drawn for the very size in use, with nothing scaled a second time
- [ ] Drawing at the exact scale can still be chosen, and its checks pass
- [ ] Checked on both processors, and looked at on the M1 Air
