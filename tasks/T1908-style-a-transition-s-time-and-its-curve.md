---
id: T1908
title: Style: a transition's time and its curve in two variants, and one overwrites the other
status: in-progress
owner: t2330-app-icon
area: kit
created: 2026-12-27
updated: 2026-12-28T20:58Z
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

## Log

- 2026-12-28T20:57Z Taken by t2330-app-icon on the coordinator's word (#17168): first what a person or an app's author sees today, before anything is built
- 2026-12-28T20:58Z Still true (TypeScript half compiled today on joint-66's code; Rust half read, not run).
  - What a person sees: only in the now playing PROTOTYPES. Around the notch, the 'Panel's time' switch (0.2 / 0.3 / 0.4 s) does nothing: all three play 0.15 s with every curve. The 'Reference app's' motion, there and in the bar's entry, also plays 0.15 s where 0.3 s is written. The shipped menu bar moves on springs given as a prop, so it is not touched.
  - What an app's author sees:
  - tiwi.view`transition ${{ time: { long: `duration-[400ms]` }, curve: { strong: `ease-[cubic-bezier(0.8,-0.001,0.2,1)]` } }}`
  - time=long alone: 0.4 s. curve=strong alone: 0.15 s on the curve. Both: 0.15 s on the curve, and nothing says so.
  - The same with two CSS variants that are both on (sm:duration-500 dark:ease-…): 0.15 s.
  - No shipped component is written this way (the task's own count of 327 styles; not redone).
  - Proposed: refuse the pair at build, naming both classes, in both halves; rewrite the prototype's Mover so its time is real.
  - Not built.
- 2026-12-28T20:58Z assigned: t2330-app-icon
- 2026-12-28T20:58Z started
