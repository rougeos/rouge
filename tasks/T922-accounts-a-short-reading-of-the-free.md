---
id: T922
title: Accounts: a short reading of the free space asks a folder for room for nothing
status: done
owner: coordinator
area: os
created: 2026-12-23
updated: 2026-12-28T02:00Z
parent: T617
---

## Goal

The account service looks every 5 seconds at how much room the disk has, and asks open folders to give some back when it runs short.

For a moment after btrfs has removed an empty piece of the disk (a data chunk, up to 1 GiB), the disk's own figure leaves that piece out. A look at that moment sees up to 1 GiB less than there is, and asks a folder for room that nobody needs.

Seen once on 2026-12-23 in a hosted run of T617's tests: a plan to take 831 MiB. On a small test disk the figure was 832 MiB short, one chunk. The code is main's, not that branch's.

Nothing is lost by it: a folder does a piece of work for nothing. So it waits behind the bricks.

## Done when

- [x] A look that finds much less room than the one before is not acted on until a second look agrees
- [x] A test in which the figure is short for one look, and no folder is asked

## Log

- 2026-12-23T16:51Z The smallest repair I know (not tried): in rebalance_pass, when the plan has a shrink and nobody waits for the room, read the partition again a second later without a commit, and shrink only by what both plans ask. A reading before the commit alone does not do: an earlier commit, anyone's, wakes the same cleaner
- 2026-12-23T16:51Z A precision for the goal: on the hosted run nobody read the short figure itself. It is inferred from the size of the pass's plan (831 MiB) and from the scratch disk, where the figure was read one chunk short (832 MiB, one look in 50 million)
- 2026-12-23T17:12Z It is less rare than I said: in both hosted runs so far (51377534470 and 51388073962) the pass right after a taken-back sign-out planned to take exactly 831 MiB, and the pass half a second later planned nothing. On the build machine it never came by itself in the same test. So after the service's own commit it can be the rule on some machines, not the exception. The figure itself was still not read on the runner
- 2026-12-27T19:54Z Taken up in base/account-room (with T178's repairs), not merged yet: a second look, one second later, before a shrink that nobody waits for; a root test with the figure short for one look.
- 2026-12-28T02:00Z checked: A look that finds much less room than the one before is not acted on until a second look agrees
- 2026-12-28T02:00Z checked: A test in which the figure is short for one look, and no folder is asked
- 2026-12-28T02:00Z done

## Result

On main with the fifteenth joint branch (46115f82d); code and test read by the coordinator.
  - The look every few seconds acts on a shortage only when a second reading, a second later, asks for the same.
  - The test makes the figure short for a moment, and no folder is asked; short for longer, it is believed.
  - A sign-in that waits for room still acts on one reading: that goes on in T354.
