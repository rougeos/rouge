---
id: T1908
title: Style: a transition's time and its curve in two variants, and one overwrites the other
status: done
owner: t2330-app-icon
area: kit
created: 2026-12-27
updated: 2026-12-29T00:03Z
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

- [x] A style that sets a transition's time in one variant and its curve in another draws both, or is refused at build with the two names; the same in the TypeScript and the Rust half, with a test seen red
- [x] Every such style of the library, the shells and the apps is listed, and what each plays before and after
- [x] The now playing panel beside the notch takes the time the owner names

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
- 2026-12-28T21:03Z On the coordinator's word (#17176), with T2348. Built: two variants that can both be on, each with a part of one value, are refused in both halves, naming both classes ($ variants of a component, and CSS variants in one list).
  - The values made of parts: a transition's time and curve (and an entrance's), a position's edges, a border's widths, the corners, a shadow or ring and its color, a gradient, an offset, a line height.
  - Found on the way: a CSS variant's border widths or corners dropped the base's (border-2 dark:border-l-4 was 0 on three sides); it keeps them now.
  - Search of the library, shells, apps and prototypes, two places:
  - Section's only row: rounded its lower corners alone, now all four.
  - The now playing prototype's Mover: played 0.15 s for 0.2, 0.3 or 0.4; now says duration-150. The 'Panel's time' switch is gone.
  - gh-52385071533 runs the tests, both resolvers against each other, and each half with its check taken out.
- 2026-12-28T21:28Z Head 363cf6eda0 on kit/t1908-style-parts (one commit over kit/joint-66). gh-52387220968: types ok; 3547 tests, 3540 pass, 0 fail, 7 skipped; both resolvers equal on 908 class lists and 84 component cases; with the check taken out the TS test, the Rust test and the compile_fail case are each red.
  - The first run also found one true case in our own comparison components: an extension's shadow against its base's shadow color; both halves now compare across tiwi(Base).
  - The Mover keeps the 0.15 s the owner saw, written in it; the 'Panel's time' switch is gone.
- 2026-12-28T21:28Z checked: A style that sets a transition's time in one variant and its curve in another draws both, or is refused at build with the two names; the same in the TypeScript and the Rust half, with a test seen red
- 2026-12-28T21:28Z checked: Every such style of the library, the shells and the apps is listed, and what each plays before and after
- 2026-12-28T21:28Z checked: The now playing panel beside the notch takes the time the owner names
- 2026-12-28T21:29Z Accepted for the 67th build of the desktop: 363cf6eda0.
- 2026-12-28T23:09Z In the 67th's joint tree (kit/joint-67), whose whole runs are going; closed once it is on main.
- 2026-12-29T00:03Z done

## Result

On main with the sixty-seventh build (d3b0f05777). A style whose two variants each set a part of one value is refused at build, with both names, in TypeScript and in Rust.
