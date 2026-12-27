---
id: T1394
title: Checks: the desktop's workflow gives its verdict in about 14 minutes, twice what our notes say
status: queued
owner: queued: the performance review of the week of 2026-12-28
area: kit
created: 2026-12-24
updated: 2026-12-27T10:12Z
---

## Goal

The workflow that checks the compositor runs in four parts side by side. Our notes promise a verdict in about 7 minutes.

The apps side read the last eight complete runs: the slowest part took 830 s from start to end in the middle case. The checks and the clean-up alone take 605 to 683 s; on one x86_64 machine the packages took another 138 s.

The compositor's checks have grown with what it does: about 5,400 on each processor type. Either there are more parts, or the steps that cost most are made shorter, or the packages come with the machine's image.

More parts mean more machines at once, and each pays for its own start. So measure first.

## Done when

- [ ] Where the time of a part goes is measured on both processor types: the machine's packages, the build, each step, the clean-up
- [ ] The verdict comes in about 8 minutes from the start, or the page says what stands in the way and what lifting it would cost
- [ ] AGENTS.md, agents/ci.md and the workflow's page give the time that is measured then

## Log

- 2026-12-24T21:32Z To measure in the same review, on arm64 (from T426's measurements on a hosted runner): the C library reserves 2 MB pieces for each thread that allocates, and the compositor holds about 4 MB more for it than it uses. glibc.malloc.hugetlb=0 or one arena took it away there.
  - Our apps have had two arenas since T522; the compositor and the desktop's other services have not. The runner has glibc 2.43 and the image 2.44, so it is first read on an image.
- 2026-12-24T22:30Z From T1507's first reading on one of the two real machines, for the review: with a large translucent window of ours in front of an app that draws all the time, the desktop fell below the screen's rate, with the cheaper blur too. With a smaller one it holds it. To be measured with the size of the window as the only difference: the processor's part, the card's part, and what a blur at a smaller scale would give.
- 2026-12-25T06:20Z One more way for `first-size` to be red on a slow machine: main's run 51735010759, macOS 27, the case `late`.
  - The window waited its whole 150 ms, and the size was told 2 ms after that. The rule for "not judged" (T1111) covers a size told in time, or more than 50 ms late, and not this.
  - The app's own second render came 114 ms after its first, where 40 are asked for. So the machine was late at each step.
  - Seen once. To be counted with the others in this review, and the rule widened only with an argument.
- 2026-12-25T08:47Z For the review: the compositor's frame-time check (T586) knows a machine loaded by other programs, and not one that is slow by itself. On 2026-12-25 it failed on such a runner, 5.37 ms where 5.0 is allowed, with four free cores and no waiting (51750804543); the same code takes 1.1 ms elsewhere. The framework's canvas check measures the runner's own speed first; the same could be done here.
- 2026-12-26T16:07Z For this review, from T1714: without a graphics card a blurred entrance of a panel of 640 by 300 points takes 58 ms a frame at scale 1 and 227 ms at scale 2 on a hosted runner, so it has room for a few frames only.
  - To measure first: a notice, which is much smaller. To weigh then: whether the software painter leaves the blur out of an entrance and only fades and scales.
- 2026-12-27T03:30Z For the review: the Tasks app runs git three times, one after the other, before it draws its first picture (seen while looking for T1887's cause). Starting them after the first picture, or side by side, would show the window sooner. Not measured yet.
- 2026-12-27T10:12Z From the level bars' work (T1614): with empty caches the first change of song in the menu bar stalls while the drawing code is compiled for its first use. Seen on hosted machines that draw in software, on main without that change; a check of the item's width passes only because an earlier one has filled the caches. To look at in the review: what a person sees at the first use after an installation or an update, on a real card, and whether the common draws can be prepared while nothing waits for them.
