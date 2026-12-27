---
id: D215
title: The renderer's upstream is followed behind a gate; the pin moves every two to four weeks, not weekly
status: decided
date: 2026-12-21
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D67]
specs:
  - specs/13-app-framework.md
  - kit/patches/rune/README.md
  - kit/docs/renderer-upstream/
---

# D215: The renderer's upstream is followed behind a gate

We keep following Rune's upstream after its rewrite of 2026-12, but nothing of upstream's new
code reaches `main` or an image until our own suites have passed on it and it has been measured.
The framework's pin then moves every two to four weeks instead of every week, with security
fixes picked in between, and each move comes with a written reading of where upstream went.

**Status:** decided on 2026-12-21 by the owner, answering task T333 with its first option:
"Let's give it a try." It refines [D67](D067-rune-changes-are-patches-on-our-own-fork.md), whose
refinement of 2026-12-16 had set the rebase at least once a week.

## Context

Our changes to the renderer are commits on our own fork, rebased on upstream (D67). The first
weekly rebase was started on 2026-12-21 (task T042), after the owner asked "Have we pulled new
changes from rune by the way? Their repo moves fast.", and then: "We need to make sure we have a
strong anti-regression test suite for our changes by the way, as they may break some of them as
they make changes." and "Let's also be critical of what they've changed. If it goes in directions
that conflict with the project, we might decide to fork at some point."

The agent doing the rebase read upstream's history from our base (2026-12-14) to its head and
the coordinator checked the main figures against a clone:

- 2,563 commits in one week, 2,527 of them from one account, between 156 and 815 a day.
- Upstream replaced nearly all of its outside foundations with code of its own: windowing, the
  GPU layer, text shaping and fonts, layout, accessibility, D-Bus, the SVG and image decoders,
  and the smaller parsers. Thirteen vendored forks were deleted (about 451,000 lines). The
  packages it takes from the registry fell from 606 to 176; its own crates went from 40 to 96
  and its own Rust from 3.11 to 4.75 million lines.
- Upstream states no reason for this in its plan, its working rules or its commit messages.
- Its license did not change (MIT). No fuzzing was found. The sites marked `unsafe` rose from
  about 7,300 (plus 4,200 in vendored code) to about 17,900.
- Every one of the 99 names of the renderer that our backend uses still exists. 152 of the 202
  files our patches touch moved, and three patches need rewriting, so moving to upstream's head
  is a port of our patches, not a rebase.
- Upstream's own checks run no arm64 Linux and no Wayland session; the GLES fallback on Linux
  is gone.

So the code that reads untrusted input (fonts, images, SVG, the Wayland and D-Bus wire) is days
old, written at hundreds of commits a day, and not tested on our platforms by anyone but us.

## Options considered

1. **Follow, behind a gate.** Port our patches to upstream's head on a branch now. The pin on
   `main`, and so the image, moves only when our full suites are green on it on both
   architectures and its size, memory and pictures are measured; features we do not use are
   turned off. After that the pin moves every two to four weeks, with security fixes picked in
   between, and a reading like this one each time.
2. **Hold at our base for two to four weeks**, picking only security fixes that touch code we
   run, and let the rewrite settle before porting. Cheapest at once; our new patches would keep
   landing on the old base, and nothing would be learned about whether upstream's head works
   for us.
3. **Hard fork at our base**, keeping the mature outside foundations and no longer following.
   The agent's estimate of the cost: 300 to 600 upstream fixes a week to read and port by hand,
   and about 825,000 lines of the renderer's own code to maintain alone.
4. **Follow without the gate**: move the pin as soon as the port's run is green.

The agent's verdict was to follow with care. The coordinator recommended the first option.

## Decision and why

The owner chose the first option: "Let's give it a try." No further reason was given, and the
words say what it is: a trial, not a commitment to upstream's direction.

The reasons below are the coordinator's, from the recommendation the owner accepted:

- What we build on still exists, so following is possible, and a hard fork would cost more each
  week than the port costs once.
- The new foundations are unproven, so they are not taken on trust: our own suites, on both
  architectures, are the gate, with the regression checks for each patch we carry (written in
  the same task, at the owner's request).
- A weekly pin move would put a port of this size, and a week of unreviewed new code, on `main`
  every week. Two to four weeks gives upstream's changes time to be corrected upstream first.

## What it costs, and what was accepted

- `main` stays on the old base until the gate is passed; renderer patches written meanwhile are
  made on the old base and ported again.
- Between pin moves we are behind upstream's fixes, except the security fixes we pick by hand;
  that needs someone reading upstream's history for them (a step of the rebase task).
- Each move needs the measurements (binary size, peak build memory, cold build time, pictures
  sorted by difference) and a reading of upstream's direction, which is work each time.
- The question of a hard fork is not closed. The reading at each move says whether the tripwires
  were crossed: an interface we build on removed, a license or governance change, a dependency
  under a license we do not take, support for our platforms narrowed further, or data sent
  anywhere. If one is, the question goes back to the owner.
- Whether our suites are a sufficient gate for code that reads untrusted input is not shown;
  no fuzzing of ours exists either.

## Refinement, 2026-12-24: tracked for now, a fork of our own likely later

The coordinator asked when the second move should be made (task T385), after a reading of upstream's
three days since the first. The owner chose January, and said how they see the longer run:

"At some point we'll probably fork and do our own thing, optimized for our own needs. For for now I
think it still makes sense to track their work. We'll rebase in Jan then."

- The gate stands as it is. The next move is made between 4 and 18 January 2027.
- A hard fork is no longer only what a crossed tripwire would lead to: the owner expects it at some
  point, for our own needs. When is not set, and it is theirs to say.
- The coordinator's addition, so that the choice can be made on facts when it comes: the reading at
  each move also says what following cost this time, and what we would do differently in the renderer
  if it were ours alone.

## Links

- Task T042 (the regression table, the port, the reading) and T333 (the choice).
- The reading: `kit/docs/renderer-upstream/` (one dated file a move; the first lands with T042).
- The steps of a move: [kit/patches/rune/README.md](../kit/patches/rune/README.md).
- [specs/13-app-framework.md](../specs/13-app-framework.md), the renderer underneath.
