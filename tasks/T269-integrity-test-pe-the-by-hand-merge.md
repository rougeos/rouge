---
id: T269
title: Integrity test PE: the by-hand merge control fails at random
status: in-progress
owner: coordinator
area: os
created: 2026-12-21
updated: 2026-12-21T04:35Z
---

## Goal

The integrity test PE (unsigned extensions on the ESP are not merged, T218) fails at random on its own control step:

'rouge-it-sx-uki (sysext): its marker written when let in by hand: False', while the log beside it shows the by-hand merge did happen ('Using extensions rouge-it-sx-uki.raw', 'Merged extensions into /usr', 'Unmerged /usr').

Seen twice in about fourteen runs: run 50486205808 or 50490326885 on base/delivery-install (2026-12-19) and run 50703227256 on base/no-tpm-keepers (2026-12-21), always on the second of the four images, green on main before and after.

It is the test's control (that the image would merge if let in), not the product's refusal, but a red run on main holds the lab tag back and costs a 40 to 60 minute rerun each time.

## Done when

- [ ] The cause is known from the logs of both failures and a reproduction (not a guess): what the control reads, and when, relative to the merge and the unmerge that follows the first image's
- [ ] The control is fixed so that it cannot read before the merge is in place or after the unmerge, and still fails if the marker is truly absent (seen failing with a marker removed)
- [ ] Twenty runs of the PE case in a loop on a build machine pass

## Log

- 2026-12-21T03:09Z Coordinator: not the same cause as U3's random failure found today (a polluted console line): this test reads through SSH.
  - What it checks is that 'dmesg | grep -c <marker>' prints exactly 1 after the by-hand merge, tmpfiles and unmerge;
  - so the count was 0 (the line not yet in the kernel log, or tmpfiles not run) or more than 1. The failing run's evidence prints the two outputs after the verdict line: start there
- 2026-12-21T04:35Z started
