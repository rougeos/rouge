---
id: T1908
title: Style: a transition's time and its curve in two variants, and one overwrites the other
status: queued
owner: t451-window-align
area: kit
created: 2026-12-27
updated: 2026-12-27T02:05Z
parent: T614
---

## Goal

A style plays the time that is written in it.

The panel that opens beside a laptop's notch is written to take 0.3 s and takes 0.15 s. Its time stands in one variant and its curve in another. The style compiler works out each variant against the base alone, so the variant with the curve carries the base's time along and overwrites the other. Nothing warns.

- Found while the frames of T614's preview were compared with real ones.
- It is older than that work: when the owner judged the panel on 2026-12-21, it played in 0.15 s. The switch between three times did nothing on two of the curves.
- One such style was found among the 327 with variants that were read, in TypeScript only.

The owner says whether the panel then takes 0.3 s or keeps the 0.15 s that they saw.

## Done when

- [ ] A style that sets a transition's time in one variant and its curve in another draws both, or is refused at build with the two names; the same in the TypeScript and the Rust half, with a test seen red
- [ ] Every such style of the library, the shells and the apps is listed, and what each plays before and after
- [ ] The now playing panel beside the notch takes the time the owner names
