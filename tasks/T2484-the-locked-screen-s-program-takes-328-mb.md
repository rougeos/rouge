---
id: T2484
title: The locked screen's program takes 328 MB with software drawing
status: in-progress
owner: t2330-app-icon
area: kit
created: 2026-12-28
updated: 2026-12-29T00:00Z
---

## Goal

On the image of 2026-12-28, in a virtual machine without a graphics card, the program that draws the locked screen and the sign-in screen takes 328 MB. The compositor beside it takes 59 MB.

It runs the whole time that a person is signed in, and once more for each person who is. On a computer with little memory that is room which their apps do not have.

## Done when

- [ ] It is known what the memory goes to, measured part by part, with software drawing and with a graphics card
- [ ] What costs memory and gives nothing is gone, with the number before and after
- [ ] A limit is in the check, so that it does not grow again unseen

## Log

- 2026-12-28T22:00Z started
- 2026-12-28T22:01Z kit/tests/bench/lock_memory.py written (kit/t2484-lock-memory 9f37adc8fb): the lock program at rest under our compositor by part, beside the desktop's program, an empty one and Node; first run gh-52394844393 (hosted x86_64, software drawing). T2483 is on kit/joint-67.
- 2026-12-28T23:03Z First table sent to the coordinator (gh-52397530563, hosted x86_64, software drawing): an empty program of ours 249 MB Pss, of which graphics drivers 80; the lock 298 open, 323 locked, 344 at sign-in; the gold costs about nothing. Shell and lock surfaces need a GPU surface even when told to draw on the processor (gh-52402295520). Still running: gh-52404650418.
- 2026-12-28T23:04Z For the later step, not now (coordinator, item 5): drawing the shell's and the lock's surfaces with no graphics driver at all would take a processor presentation path for those surfaces in our renderer fork: today, with no driver, the empty program exits with 'could not create its GPU surface' even when told to draw on the processor (hosted x86_64, gh-52402295520). It would take off up to the drivers' 80 MB of the empty program's 249 and much of the 49 MB that the software GPU holds in the C library, for each program, on a computer without a card only. kit/docs/records/app-memory.md reckoned 500 to 700 lines in the renderer, kept at each rebase. Order now: free memory given back at rest; only the driver that fits; the lock's program ended behind another's desktop; a proposal for the open desktop. My table's runs did not set the launcher's two memory pools: being measured again as the image starts it.
- 2026-12-28T23:26Z gh-52404650418: an app's window loads no graphics driver on a computer without a card (demo 121-124 MB Pss); only shell and lock surfaces do. Locked without a card, the program takes 3.4 s of processor in 65 s, and 0.14 s where the figures change without the roll.
- 2026-12-28T23:27Z Correction: the 'empty program' of the first table was a surface of the shell, not an app. An app's window loads no graphics driver on a computer without a card (gh-52404650418). So the goal's memory is a matter of the desktop's and the lock's programs (and other shell surfaces), not of apps; and those rows of the C library were read without the launcher's two pools (read again with them since).
- 2026-12-28T23:28Z Clock without a card (coordinator, #17569): kit/t2484-still-figures 76e8e228d9, one commit on kit/joint-68: the figures change with no roll where the lock's state has no moves (hasMoves, T2220). Checks in gh-52408473621. To tell os-coordinator when it is in.
- 2026-12-29T00:00Z Item 1 written: kit/t2484-trim 4600275df5 on kit/joint-68 (one trim 3 s after the last frame; a line in the lock's check). Measured beforehand (gh-52408309711): the trim gives 3 to 38 MB of the locked and sign-in screens, the next letter no later (53 ms). Checks and before/after in gh-52413186307. Clock: kit/t2484-still-figures 3c4c29d78c, checks in gh-52413033945.
