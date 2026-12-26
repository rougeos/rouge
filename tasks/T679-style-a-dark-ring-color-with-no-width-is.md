---
id: T679
title: Style: a dark ring color with no width is dropped silently
status: done
owner: t451-window-align
area: kit
created: 2026-12-23
updated: 2026-12-23T19:34Z
---

## Goal

Found by the window edge's agent (T622), 2026-12-23: a dark: ring color with no dark: ring width beside it is dropped without a word (kit/packages/style/src/resolve.mjs).

A class that does nothing must be an error, as every other class the library does not know.

## Done when

- [x] A dark: ring color alone takes the width of the light ring, or is refused with a message that says why; a test for each

## Log

- 2026-12-23T17:18Z assigned: t451-window-align
- 2026-12-23T17:19Z started
- 2026-12-23T17:32Z Read, and found to be one fault with T700: a class under a variant was worked out with the base's variables only, and said nothing when the class that draws (the ring's width, the gradient's direction) was under another.
  - Done in both resolvers on kit/t679-style-drops: a ring, a shadow, a gradient and an offset are worked out in each set of variants where their classes meet, in the core's own order. dark:ring-line-2 alone takes the light ring's width.
  - Where a style has no part for it (two states at once, a ring on hover), it is an error that names the class and says why.
  - Every styled module compiled before and after (375 modules, 3,625 class strings): no style differs but T614's three, and no new error.
- 2026-12-23T17:42Z Checked on 3cefd5659, a hosted trial (gh-51396212951): the Rust tests of the resolver and the macro pass, and the two resolvers agree on all 826 class lines (37 of them new, for these three tasks) and all 81 components (5 new).
  - On the TypeScript side 75 tests pass; 19 faults put in one at a time are each found by a test. The same for the Rust side is running.
  - Closed on the way, as each was dropped without a word:
  - in a variant, a class a state cannot draw (hover:px-4), when the base also says something of that state
  - a color alone in a plain className string (cn("ring-2 ring-line-1", isOn && "ring-accent"))
  - the curve at rest under a duration in a variant (ease-overshoot md:duration-300), in TypeScript only
  - bg-none after a gradient, and a direction's corner under another direction, in Rust only
  - A finding, not changed: two component states written together (open:selected:bg-black) compile, and the core never draws them (from reading its layering, not from a run).
- 2026-12-23T17:50Z Head 41b949df4. Faults put in one at a time, on both sides, are each found by a test: 20 in TypeScript, 19 in Rust (gh-51397397700, gh-51398343535). The first round in Rust let three through; two tests were tightened and one case added for them.
  - Fixed with it: an error on what a state cannot draw named the last class of the string and not the one at fault (hover:border hover:bg-black named hover:bg-black).
  - The full kit run 51398923653 is going.
- 2026-12-23T18:17Z The full kit run 51398923653 on 41b949df4 is read: every part passes but one line, first-size.ours, in shard 1 (610 lines pass there). It is not this change's: that check (T865) needs our compositor and ran in a shard without it; main has moved it to shard 2 since (6cfa6e08e).
  - main is merged in: 8d224d29b is main and exactly this change (27 files). The style package's tests pass on it, and a full run on it is started, so that the landing has a green one.
- 2026-12-23T18:18Z The coordinator has 41b949df4 in the next joint tree, so the run on the merged head 8d224d29b is cancelled at its word; the joint tree's full run is the one that counts for the landing.
- 2026-12-23T18:22Z checked: A dark: ring color alone takes the width of the light ring, or is refused with a message that says why; a test for each
- 2026-12-23T19:34Z done

## Result

On main in d0eaac6e7: a class that does nothing where it is written fails the build and says why; kit run 51407557066 and desktop run 51407565533, read job by job (Linux arm64 and macOS).
