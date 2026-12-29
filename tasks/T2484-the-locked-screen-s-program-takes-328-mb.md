---
id: T2484
title: The locked screen's program takes 328 MB with software drawing
status: done
owner: kit-coordinator
area: kit
created: 2026-12-28
updated: 2026-12-29T07:42Z
---

## Goal

On the image of 2026-12-28, in a virtual machine without a graphics card, the program that draws the locked screen and the sign-in screen takes 328 MB. The compositor beside it takes 59 MB.

It runs the whole time that a person is signed in, and once more for each person who is. On a computer with little memory that is room which their apps do not have.

## Done when

- [x] It is known what the memory goes to, measured part by part, with software drawing and with a graphics card
- [x] What costs memory and gives nothing is gone, with the number before and after
- [x] A limit is in the check, so that it does not grow again unseen

## Log

- 2026-12-28T22:00Z started
- 2026-12-28T22:01Z kit/tests/bench/lock_memory.py written (kit/t2484-lock-memory 9f37adc8fb): the lock program at rest under our compositor by part, beside the desktop's program, an empty one and Node; first run gh-52394844393 (hosted x86_64, software drawing). T2483 is on kit/joint-67.
- 2026-12-28T23:03Z First table sent to the coordinator (gh-52397530563, hosted x86_64, software drawing): an empty program of ours 249 MB Pss, of which graphics drivers 80; the lock 298 open, 323 locked, 344 at sign-in; the gold costs about nothing. Shell and lock surfaces need a GPU surface even when told to draw on the processor (gh-52402295520). Still running: gh-52404650418.
- 2026-12-28T23:04Z For the later step, not now (coordinator, item 5): drawing the shell's and the lock's surfaces with no graphics driver at all would take a processor presentation path for those surfaces in our renderer fork: today, with no driver, the empty program exits with 'could not create its GPU surface' even when told to draw on the processor (hosted x86_64, gh-52402295520). It would take off up to the drivers' 80 MB of the empty program's 249 and much of the 49 MB that the software GPU holds in the C library, for each program, on a computer without a card only. kit/docs/records/app-memory.md reckoned 500 to 700 lines in the renderer, kept at each rebase. Order now: free memory given back at rest; only the driver that fits; the lock's program ended behind another's desktop; a proposal for the open desktop. My table's runs did not set the launcher's two memory pools: being measured again as the image starts it.
- 2026-12-28T23:26Z gh-52404650418: an app's window loads no graphics driver on a computer without a card (demo 121-124 MB Pss); only shell and lock surfaces do. Locked without a card, the program takes 3.4 s of processor in 65 s, and 0.14 s where the figures change without the roll.
- 2026-12-28T23:27Z Correction: the 'empty program' of the first table was a surface of the shell, not an app. An app's window loads no graphics driver on a computer without a card (gh-52404650418). So the goal's memory is a matter of the desktop's and the lock's programs (and other shell surfaces), not of apps; and those rows of the C library were read without the launcher's two pools (read again with them since).
- 2026-12-28T23:28Z Clock without a card (coordinator, #17569): kit/t2484-still-figures 76e8e228d9, one commit on kit/joint-68: the figures change with no roll where the lock's state has no moves (hasMoves, T2220). Checks in gh-52408473621. To tell os-coordinator when it is in.
- 2026-12-29T00:00Z Item 1 written: kit/t2484-trim 4600275df5 on kit/joint-68 (one trim 3 s after the last frame; a line in the lock's check). Measured beforehand (gh-52408309711): the trim gives 3 to 38 MB of the locked and sign-in screens, the next letter no later (53 ms). Checks and before/after in gh-52413186307. Clock: kit/t2484-still-figures 3c4c29d78c, checks in gh-52413033945.
- 2026-12-29T00:25Z gh-52413033945: the clock's branch passes types, the lock's 34 and sign-in's 32 lines; two tests red: mine was written wrong (repaired next), and windowReport.test.mjs does not know the field windowPictures, which is on kit/joint-68 without this change.
- 2026-12-29T00:35Z Item 3 (ending the lock's program on a desktop behind somebody else's): decided, not built (coordinator, #17718). The order of events:
  - 1. Mei is in front; her compositor locks and asks; Tom is told get_ready, draws and is brought forward. Mei is behind.
  - 2. Tom's desktop may not answer within 3 s: Mei is brought back with no get_ready and is not waited for.
  - 3. Later Mei is picked again: she gets get_ready and has 1.5 s for her program's new picture, else the cover comes.
  - 4. A program ended meanwhile must first load Node, our module and the drivers: with no card 0.65 to 1.0 s warm and 2.2 to 3.1 s cold (hosted runner).
  - So there are moments in which it is needed and missing. A safe shape for later: end it only after minutes behind, and only where the base gives get_ready more time than a cold start takes.
- 2026-12-29T00:35Z Item 4 (the lock's program on an open desktop, some 300 MB without a card): decided, neither now (coordinator, #17719). Hosted x86_64, 1920 x 1080.
  - Started when the screen dims or at the press, ended while open: saves the 298 MB a person; the start takes 0.65 to 1.0 s warm and 2.2 to 3.1 s cold, with the compositor's cover meanwhile, and the lock key and a closed lid give no warning.
  - Kept, with what it draws let go while open: saves about 54 MB (surfaces with nothing on them measured 244); the first picture then costs a full draw, not measured.
- 2026-12-29T00:35Z Item 5, for a task after the 69th: draw the shell's and the lock's surfaces with no graphics driver where no card is.
  - What it takes: a way in our renderer fork to draw an overlay, layer or lock surface on the processor and hand it to the compositor in shared memory, as a window already is; today such a surface needs a GPU surface, even when told to draw on the processor. An earlier reckoning (kit/docs/records/app-memory.md): 500 to 700 lines in the renderer, kept at each rebase.
  - What it saves, on a computer without a card: an app's window there loads no driver (demo 121 MB Pss), while an empty surface of the shell takes 249, so up to some 125 MB for each shell program; drivers are about 80 of it and the software GPU's own memory about 49.
  - The clock's figures and other moving things would then cost far less processor time too.
- 2026-12-29T00:47Z Clock: 4544bebb81 green on x86_64 (gh-52416736661) and arm64 (gh-52416744614) but for one test of the older base; sent to the coordinator.
- 2026-12-29T00:54Z Item 2 (only the drivers that fit the card): measured, not built.
  - Hosted x86_64, no card, three runs each (gh-52418204447). The drivers other than lavapipe are 20 to 21 MB of Pss in a program, 4.3 MB of it private; the rest is file pages that every Vulkan program shares. With one driver offered: desktop 257 to 235 MB, lock open 294 to 274 MB.
  - So for the desktop's and the lock's programs together: about 9 MB surely (private), about 25 MB only while no other program has those files mapped. With a card, apps load them too.
  - Under the 20 MB of the stop rule in normal use, so stopped.
  - Not measured: any machine with a card, and what lavapipe and LLVM cost there when loaded and never used (that could raise the figure), and arm64.
- 2026-12-29T01:39Z The limit is in the lock's check (kit/t2484-limit f7cbb7e21b): the memory that is the program's own at rest, at most 170 MB on x86_64 and 230 MB on arm64. Seen on hosted runners: 122 to 140 and 190 to 194 clean; with 150 MB planted it goes red on both (gh-52424404306, gh-52424424712).
- 2026-12-29T02:03Z The still figures are drawn by AnimatedNumber itself (new isStill), so they lie at the same pixels as the approved clock (kit/t2484-clock-pixels c86c7f7c1c, gh-52425204580, arm64): the lock's pictures match with and without moves at both scales, and the single text they replace is six lines red. Processor time and memory at rest as before the repair.
- 2026-12-29T02:05Z The clock's still figures lie at the same pixels as the rolling ones, read by the coordinator and joined into the desktop's 68th build (branch head c86c7f7c1c). Before it six pictures of the locked screen differed from the approved ones by a part of a pixel.
- 2026-12-29T02:17Z Item 1 measured with nine runs each way on hosted runners, MB of Pss.
  - x86_64 (gh-52426964818): sign-in 368 to 331 median, 343 to 318 mean; locked the same (309 and 306).
  - arm64 (gh-52421946027): sign-in 339 to 334 median, 338 to 324 mean; locked no difference within the spread.
  - Handed in with the limit as kit/t2484-limit f7cbb7e21b.
- 2026-12-29T02:18Z The trim and the locked screen's memory limit are in the desktop's 68th build (kit/joint-68 94d2b752d9). Nine runs of each on x86_64: sign-in's median 331 MB with it, 368 without; locked, the same.
- 2026-12-29T03:19Z checked: What costs memory and gives nothing is gone, with the number before and after
- 2026-12-29T03:19Z checked: A limit is in the check, so that it does not grow again unseen
- 2026-12-29T04:31Z Nobody works on it at the moment: what is left waits for the owner, an image or a later build, and the coordinator holds it.
- 2026-12-29T06:12Z assigned: kit-coordinator
- 2026-12-29T06:12Z Nobody works on it now: what is left waits for an image on the test computer. The coordinator holds it.
- 2026-12-29T07:42Z checked: It is known what the memory goes to, measured part by part, with software drawing and with a graphics card
- 2026-12-29T07:42Z done

## Result

With a graphics card the program takes far less than with software drawing, read on the test computer: most of the large figure was the software driver's own. What cost memory and gave nothing is gone, and a limit in the check keeps it from growing unseen.
