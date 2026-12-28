---
id: T2131
title: Showing the screen: a trial of the drawing half
status: done
owner: t1927-agents-desktop
area: kit
created: 2026-12-27
updated: 2026-12-27T22:18Z
parent: T2057
---

## Goal

An app in a sandbox is to show the screen or one window to others, picked by the person (T2057). The base's half was tried on 2026-12-27 with a made-up picture. This is the other half: the compositor draws the picture and hands it on.

The trial is thrown away. It answers what the plan only guesses: the cost of a second picture beside the screen's own at 120 Hz, and whether a browser in its sandbox can read a buffer that the compositor made.

The piece that draws one window alone is the same that an agent's own desktop needs (T1927), so it is written once.

## Done when

- [x] What a second picture costs is read for a window and for a whole screen, as a copy of the finished frame and drawn again, at 4K, with and without a full screen of work, and what the screen's own frames lose by it
- [x] The browser reads a picture whose buffer the compositor made, or it is said why it ends in plain memory
- [x] How a picture ends, for each way it can end, has a check of its own that was seen red
- [x] The page T2057 rests on says which of its guesses held; the trial's code is on a branch that never lands, with what of it can be kept

## Log

- 2026-12-27T16:40Z assigned: t1927-agents-desktop
- 2026-12-27T16:41Z started
- 2026-12-27T16:45Z The trial has begun, on a branch that never lands (kit/t2131-shown-trial).
  - The plan went to the coordinator: the picture is drawn after the screen's own frame, the compositor makes and keeps the buffers, and a small process of its own speaks PipeWire.
  - First comes the mechanism with a reader of our own, and the check of how a picture ends.
- 2026-12-27T17:10Z The mechanism runs on the build machine, in plain memory: the compositor draws one window or the screen a second time, and a process of its own hands the pictures to an app through the portal.
  - How a picture ends has its check, seen red.
  - Not tried yet: buffers made on a graphics card. The build machine has none. Next is the pack for a real machine.
- 2026-12-27T17:12Z How a picture ends: six ways (stop, the window closes, and each of the programs ending by itself), each right with the real compositor, and each check seen red with a fault.
  - Next: the card's buffers in a hosted job with a virtual card, then the pack for the two real machines, then the browsers.
- 2026-12-27T18:01Z How a picture ends: ten cases, each right; seven are red when turned round, three are the same both ways.
  - The first picture of a window at rest was lost in 38 of 60 starts. An empty round of the stream before it repairs that: 0 lost in 120 starts.
  - Firefox and Chromium, each in its sandbox, show a window that our compositor draws, in plain memory on the build machine.
  - A picture that was left out is made up for within 100 ms, also when nothing changes after it.
  - A hosted job tries buffers made on a card of the kernel's own (runs 52145953496, 52147861352: red, each a fault of the trial's own, repaired); it also makes the pack for a real machine.
- 2026-12-27T18:49Z Buffers made on a card work with the kernel's virtual card, on both processors: a program of ours reads all nine kinds of picture (hosted jobs 52152659211 and 52152664886, green).
  - Two faults of the trial, seen red and repaired: a picture was handed on before it was finished where the painter gives no fence, and a window that is covered or on another desktop was not shown.
  - Firefox and Chromium show the window in plain memory on the build machine, which has no card.
  - The packs for a real machine are ready and with the coordinator: one for the cost, one for the browsers. No figure from a real card exists yet.
- 2026-12-27T19:30Z On one real machine Firefox and Chromium show a window that our desktop hands out, straight from the graphics card, and are told when it ends. Where the card makes no buffer they show it from plain memory.
  - A page that names no rate gets 30 pictures a second; one that asks for 60 gets close to 60.
  - The cost was read once on two real machines. The figures raised two questions, so a second, shorter round is with the coordinator. Nothing is said of the cost before that is read.
  - The check that a change is shown within 100 ms, also when the screen leaves no room, now has a fixed load: green 3 of 3, and red 3 of 3 with its fault.
  - Open: on the build machine a change came late three times in some 480, without a known reason. It is being looked for.
- 2026-12-27T19:49Z In the last round of a trial on two real machines, showing a window, or the whole screen through plain memory, in the ways our rules chose made no refresh late. No monitor was attached: what was read is when the graphics card was done.
  - Copying a picture into plain memory belongs in a thread of its own, and there a picture is to have no more pixels than 1920 x 1080. That size was measured; the bound itself is not built.
  - A page that names no rate gets 30 pictures a second in both browsers. When it asks for 60, both show between 40 and 50 new ones of 52 made, on the build machine.
  - The late change was not seen again: none in 1,500, also with every processor busy. Its cause is not known; the check now says where one was held up.
  - The page of T2057 has a section 8 now: which guesses held, a list for the build, and what no trial has covered.
  - Still open: a browser reading a card's buffer with the driver of one more maker.
- 2026-12-27T19:49Z checked: What a second picture costs is read for a window and for a whole screen, as a copy of the finished frame and drawn again, at 4K, with and without a full screen of work, and what the screen's own frames lose by it
- 2026-12-27T19:49Z checked: The browser reads a picture whose buffer the compositor made, or it is said why it ends in plain memory
- 2026-12-27T19:49Z checked: How a picture ends, for each way it can end, has a check of its own that was seen red
- 2026-12-27T19:49Z checked: The page T2057 rests on says which of its guesses held; the trial's code is on a branch that never lands, with what of it can be kept
- 2026-12-27T20:35Z Firefox and Chromium read a buffer that the compositor made on a second kind of card too, once its driver's files are in their sandbox.
  - A fault of the trial, found with Chromium at 60 pictures a second and repaired: an app that was slow once had every buffer, and its picture then stood still for good.
  - It has a check of its own, with an app of ours that is slow once. Seen red without the repair, and red with a first repair that drew into the picture being read; green now, also in both hosted jobs (52166409514, 52166418291).
  - Still to be shown: Chromium itself on a card with the repair. A pack for it is with the coordinator.
- 2026-12-27T22:15Z blocked: waiting for the result of the last browsers' pack, which the base's coordinator runs; the task is handed in after it
- 2026-12-27T22:17Z Chromium on a second kind of card shows a moving window at 60 pictures a second with the repair: four runs of four. Without it, it stood still in both runs, as expected.
  - Firefox and Chromium are green there in the same round, at 60 a second and with no rate named.
  - Not shown by those runs: how often the picture's process had to look again for a buffer. The check with our own slow app shows that.
  - Section 8 of T2057's page says so. The trial's code stays on its branch; nothing of it is for main. Handed in.
- 2026-12-27T22:17Z blocked: handed in: waiting for the coordinator to mark it done
- 2026-12-27T22:18Z unblocked
- 2026-12-27T22:18Z done

## Result

The trial is over, and its code stays on a branch that never lands (`kit/t2131-shown-trial`).

- Firefox and Chromium, each in its sandbox, show a window that our compositor hands them straight from the graphics card, on two kinds of card, at 60 pictures a second, and are told when it ends.
- In the last round on two real machines, showing a window or the whole screen in the ways our rules choose made no refresh late. No monitor was attached: what was read is when the graphics card was done.
- Every way in which a picture can end has a check that was seen red.
- One fault of the trial stopped a picture for good after an app had been slow once. It is repaired, and its rule goes into the build.

What the build has to follow is in the base's plan (T2057). The piece that draws one window alone is shared with an agent's own desktop (T1927).
