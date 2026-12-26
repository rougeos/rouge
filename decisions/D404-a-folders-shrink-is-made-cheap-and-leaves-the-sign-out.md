---
id: D404
title: A folder's resizing is kept and made cheap, the giving back leaves the sign-out, and the limit by quota keeps being tested
status: decided
date: 2026-12-23
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D155]
specs:
  - specs/31-folders-and-free-space.md
  - specs/26-account-service.md
---

# D404: A folder's resizing is kept and made cheap; giving space back no longer delays the sign-out

A person's folder stays sized to the disk space set aside for it ([D155](D155-folders-sized-to-set-aside-space.md)), and the resizing is made cheap by three changes. Giving space back at sign-out runs in the background, after the person already sees that they are signed out. The other design, a limit by quota in place of a limit by size, is not adopted and keeps being tested in the background.

**Status:** decided on 2026-12-23 by the owner, answering task T050 (the second of four options). The changes are built (T617). The tests of the quota design go on in the background (T618).

## Context

D155 has been in the account service since 2026-12-18. Each person's folder is a file system inside one encrypted file, and the service changes that file system's size: larger at sign-in, rebalanced while people are signed in, smaller at sign-out so that the space returns to the disk.

On 2026-12-21 the owner asked what that costs, why files have to be moved at all, and whether the size could not simply be set as a number:

> "Why does fragmentation matter? Why do we have to actually move files around? Can't we just set the size and virtualize that?"

and asked to wait for measurements before deciding anything:

> "Ok. Let's wait to see what the research shows then."

The measurements (task T452; [spec 31, section 5b](../specs/31-folders-and-free-space.md)) were made on the lab PC, on folders that had been used for a while:

- **The cost grows with the folder.** At 10 GiB a sign-out's shrink took 0.5 to 3 s and wrote up to 3.7 GiB. At 100 GiB it took 4 to 10 s and wrote 3 to 12 GiB, and one sign-out in three reached the 10 s limit and gave nothing back.
- **Most of the writing is wasted.** The service tries a size, the file system refuses it after it has already moved data, and the service tries the next.
- **A used folder keeps more than it needs** even when the shrink works: 2 to 4 GiB at 10 GiB, 7 GiB or more at 100 GiB.
- **The owner's idea, a limit by quota, moves nothing and refuses cleanly at the write.** With the folder's options as built it did not hold: the folder went read-only, and once an accepted write was lost. With two options changed it held in 12 runs of 12, as long as a margin of free space was kept, and failed with none.
- **The quota design does not remove the watcher.** Freed space does not all return to the disk, so something still has to watch the disk's real free space and lower limits.

## The options

1. Keep the resizing and make it cheap, with three changes; no trim.
2. The same, and keep testing the quota design in the background.
3. Leave everything as it is for now.
4. Move toward the quota design, and test it until it can be trusted.

The three changes of options 1 and 2:

- the shrink reads where the folder's data ends and picks a size that will be accepted, where today it tries sizes that are refused after moving data;
- the full shrink at sign-out only where it gives room to someone (another account exists, or an update waits for room); otherwise only the empty end is cut, which moves nothing;
- the service's pass every 5 seconds stops asking the whole disk to commit, and commits only after its own resizes.

## What the owner chose, and added

The second option, with an addition:

> "Also, let's make sure we can do that in the background, without delaying the UI state of signing out (and handle things like signing back in and such)."

So the giving back is no longer part of what a person waits for. The sign-out answers once the person's programs are ended and their data is flushed. What follows must handle a sign-in of the same person, of another person, a restart, a shutdown and an update that arrive meanwhile.

## Why

The coordinator recommended the first option. Its reasons: nothing in the measurements loses data under D155, the three changes remove most of the measured cost, and the quota design's failure, when its margin is wrong, is the one D155 exists to prevent (a folder that goes read-only, an accepted write lost), where D155's own failure is milder (it keeps more space than it needs, and writes too much).

The owner chose to keep the quota design under test as well. No reason was given beyond the choice. The idea was the owner's, and twelve clean runs neither prove it nor rule it out.

The reason for the addition is in its words: a person should not wait at sign-out for work that is done for the disk's sake.

## What it costs, and what is accepted

- **The trim is not built.** The step that also gave back free space from the middle of a folder's file was removed after five reviews found ways it could lose data. A signed-out folder therefore keeps somewhat more disk than its files need until that person signs in again.
- **Where nobody needs the room, less is given back at sign-out** than today: only the empty end. On a machine with one account and no update waiting this costs nothing that anyone can use.
- **A new state to design.** Between the sign-out's answer and the end of the giving back, the folder is neither in use nor yet closed. Who can reach it in that time, where its key is, how long that may last and what a power cut leaves are not decided here. They are the first thing T617 settles, read by the coordinator before any code, and the change is read by both outside harnesses before it merges, as every change to the account service is.
- **Background tests that may lead nowhere.** T618 takes no build run and no agent from work that unblocks someone, and ends in a recommendation to the owner: replace the resizing, or stop testing.

## What the experiments then showed (2026-12-23)

T617's experiments, on the build machine and then on the lab PC, changed how this is met, not what was asked.

- **The full shrink gives almost nothing beyond cutting the empty end.** On ten used folders of 10 GiB it gave nothing more. On two used folders of 100 GiB on the lab PC it gave back 0.1 and 1.3 GiB more, after writing 21 GB each and taking 17 to 19 s.
- **Cutting the empty end is quick and moves nothing:** 0.03 s and under 1 MB written on those folders, and never refused in 41 tries on the two machines.

So the coordinator ruled, on those folders, that the full shrink is dropped and the sign-out only cuts the empty end.

**One case then showed that this is not enough (the same day).** A folder of 20 GiB that was filled and then mostly emptied, its files deleted here and there: the files left used 2.3 GiB, and after the cut the folder still held 20.6 GiB, because a few files kept a block at its end. The full shrink brought it to 3.5 GiB in 7 s, writing 3.2 GiB. Someone who deletes a large part of their files would leave the other people of the machine without that space until they sign in again.

So the last blocks have to be moved down as well where someone needs the room. A used folder still keeps the free space inside its partly filled blocks (10 to 17 GiB on the two of 100 GiB) until its person signs in again.

**How the last blocks are moved, chosen from a measurement (the coordinator, the same day).** The kernel's own shrink, asked for one block at a time: the new end is where the folder's last block begins, so a step moves that block and no other.

Measured on a folder of 6.5 GiB that was filled and then emptied at random, on the lab PC with the test's disk in memory, so the amounts count and the times do not:

| Files left | Way | Written | Held after the cut |
| --- | --- | --- | --- |
| 704 MiB | the cut alone | nothing | 6,623 MiB |
| 704 MiB | the full shrink, in one go | 488 MiB | 833 MiB |
| 704 MiB | the shrink a block at a time (4 steps) | 489 MiB | 811 MiB |
| 2,509 MiB | the full shrink, in one go | 2,748 MiB | 3,662 MiB |
| 2,509 MiB | the shrink a block at a time (3 steps) | 2,634 MiB | 3,499 MiB |

It writes what the full shrink writes, and it can stop between any two blocks, or in the middle of one with nothing lost. Moving blocks one by one with the file system's balance command was tried too and gave back less (2,155 MiB held).

**The step in the background was built, measured and dropped (the coordinator, 2026-12-23).** It moved the folder's last blocks down while the person was signed in, one at a time. While the file system is being shrunk it really is smaller, so a person who copies files at that moment can be told that the disk is full with gigabytes free. Stopping the shrink took 1.4 to 1.6 s on a disk of 200 MB/s and 7.25 s once on a CI machine, where a copy was refused. No fixed amount of room kept free is safe on a slow enough disk.

**So both parts are in the sign-out.** The empty end is always cut (well under a second on the folders measured). The last blocks are moved down only where another account has a folder on the machine or an update was refused for room, one at a time, within 10 s. On a machine with one account a folder that was filled and then emptied keeps its space until an update asks for it.

**How the owner's addition is met (the coordinator, 2026-12-24).** The addition asks that giving space back does not delay "the UI state of signing out", and that signing back in is handled. The service's answer comes when the folder is closed and its key is gone: under a second on the folders measured where there is one account, up to about 10 s where the last blocks are moved. The desktop does not wait for that answer. The person's session has ended before it, so the sign-in screen is shown at once, with that person as "Signing out" until the folder is closed; the service gives such a folder a state of its own, "closing". Everybody else can sign in meanwhile, and the same person can too: that sign-in waits until the folder is closed, then opens it as usual. Answering before the folder is closed was not taken: it would say "signed out" while the folder is open with its key.

## Not measured

Folders of several hundred GiB, a year of real use where the tests had four sessions, and a power cut during a run of the quota design.

## Links

- [D155](D155-folders-sized-to-set-aside-space.md): the rule this refines.
- [Spec 31, section 5b](../specs/31-folders-and-free-space.md): the measurements.
- [Spec 26](../specs/26-account-service.md): the account service, where a sign-out's protocol is written.
- Tasks T050 (the question), T452 (the research), T617 and T618.
