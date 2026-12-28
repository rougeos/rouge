---
id: T1590
title: Blur: several blurred windows share their steps
status: done
owner: kit-coordinator
area: kit
created: 2026-12-26
updated: 2026-12-26T22:54Z
parent: T1566
---

## Goal

Several blurred windows in one picture are worked out one after the other today, each with its own set of steps on the graphics card.

Read on the two real machines with T1587's trial: on one of them a further blurred window costs nearly as much as the first, also when all of them together cover the same pixels. So there it is the number of steps that costs, not the pixels.

To look at: one working picture that holds the areas of all blurs that do not depend on each other, so that a frame takes the steps of one blur however many windows there are.

This follows T1587, and matters for the owner's bar of 2026-12-25: a blur at 120 pictures a second without the kept picture.

## Done when

- [x] Blurs of one pass that do not depend on each other are worked out in the same steps; one that lies over another still sees it blurred, as today
- [x] The picture is the same as before in every kind the blur's own check draws, still and moving, at each screen edge
- [x] Counted: the steps a frame takes with one, two and three blurred windows, before and after; memory at rest and at the most
- [x] Read on both real machines, by turns with the old way, before it is called a gain

## Log

- 2026-12-26T08:59Z assigned: t1587-blur-chains
- 2026-12-26T09:00Z started
- 2026-12-26T09:15Z The trial switch is on kit/t1590-shared-steps (shared steps for blurs that read no other blur's picture, two forms: taps held by the shader, or borders).
  - first hosted run: clippy clean; pictures shared against each its own, software card: held taps 0 pixels differ, borders at most 1 level of 255
  - the trial's narrowest windows could not be moved; fixed, the pack is being built again
- 2026-12-26T09:57Z Reading packs for both processor types built and sent to the coordinator (branch at 6137722e2).
  - switch off: unit tests 372/0 and the blur checks PASS 0 failed (gh-51930465514)
  - software card: shared with taps held differs in 0 pixels, screen edges too; with borders, up to 1 level inside and 21 at the edges
  - not measured: a shared picture partly empty (the trial's scenes pack fully)
- 2026-12-26T11:37Z Waiting: the reading packs are with the coordinator, for the two real machines. Nothing of mine is running.
- 2026-12-26T13:00Z Told the coordinator that sharing steps is not on main: it is only on kit/t1590-shared-steps, behind a switch that is off. main has T1587's change alone.
  - waiting for the coordinator's word before the conclusion is written
- 2026-12-26T13:02Z The coordinator decided: shared steps with held taps go to main, borders do not. Plan sent; waiting for its answer before code.
- 2026-12-26T13:12Z Final version on branch kit/t1590-shared (546b13ab8): shared steps with held taps, one way; hosted job gh-51952609739 runs the build, the checks and eight faults.
- 2026-12-26T13:57Z 7be8ae6aef: unit tests 381 passed, clippy clean; the new step material_shared PASS: 0 failed (gh-51957203577); each of eight faults put back turned it or its unit test red (gh-51955583266, and the picture-at-each-size one in gh-51957203577). Full desktop checks running: 51957222758.
- 2026-12-26T14:20Z Four review points at 6ae53b05b, the lost picture's case corrected at a0769dbb57 (a test file only). gh-51958632489: unit 381/0, materials, material_move, card_times PASS: 0 failed. gh-51959662659: unit 381/0, material_shared PASS: 0 failed; with the lost picture left in place, FAIL: 1 failed on that line. Full desktop run 51957222758 on 7be8ae6aef passed, both processors. Not yet read on the real machines in this final form.
- 2026-12-26T14:25Z Not covered: no check reaches the guard for a scale with no level past the picture's (share_steps, review point 2); the final form is not read on the two real machines, to be asked with the image that has it. The last commit is a0769dbb58 (in kit/joint-ff as ba8eb4ca0).
- 2026-12-26T14:49Z The desktop's run 51960922565 is green on both processor types but for one line of this task's check, on x86_64: under a small limit.
  - The check took its limit from the regions of the frame before the windows had moved: 655,200 is one and a half times a region at the screen's edge.
  - It draws at the new places first now. The compositor itself is unchanged.
- 2026-12-26T15:26Z checked: Blurs of one pass that do not depend on each other are worked out in the same steps; one that lies over another still sees it blurred, as today
- 2026-12-26T15:26Z checked: The picture is the same as before in every kind the blur's own check draws, still and moving, at each screen edge
- 2026-12-26T15:26Z checked: Counted: the steps a frame takes with one, two and three blurred windows, before and after; memory at rest and at the most
- 2026-12-26T15:26Z On main in 4d1679ffb: blurs that read none of each other's pictures share the filter's steps; the whole runs 51964774395 (kit) and 51965202683 (desktop) read job by job.
  - Left: the final form read on both real machines, by turns with the build before it, once an image has it.
- 2026-12-26T20:02Z A rare red of the check ("at rest after the drag", 1,920,000 bytes more without a drag) is explained and repaired in the check:
  - The window below has a working picture of its own, 800 by 600. It goes half a second after the next blur, and the check read its reference 0.49 to 0.51 s after it.
  - With the check's wait shortened the old form is red at all three scales, with the very number of the runner; the repaired one reads the right number at each.
  - The compositor held the right amount each time.
- 2026-12-26T21:42Z assigned: kit-coordinator
- 2026-12-26T21:42Z blocked: Its final form is read on both real machines with the speed trial of T1753, which runs there now
- 2026-12-26T21:42Z Nothing is left to build. The trial that runs on both real machines (T1753) holds the final form in its scenes with one, three and eight blurs.
- 2026-12-26T21:42Z unblocked
- 2026-12-26T21:42Z blocked: A trial with one, three and eight blurred windows, the build before the change and today's by turns, still has to be packed for both real machines
- 2026-12-26T21:42Z Correction of the entry before this one: the trial of T1753 has one blurred strip in its scenes, not several blurred windows, so it does not answer the last item. That needs a pack of its own, which follows once T1753 has been read.
- 2026-12-26T21:48Z The pack is being made: one, three and eight blurred windows over a moving one, the sharing on and off by turns, today's code both times.
- 2026-12-26T22:54Z checked: Read on both real machines, by turns with the old way, before it is called a gain
- 2026-12-26T22:54Z Read on both real machines, each blur on its own and shared by turns in the same visit, with one blur alone as the control. With three and eight blurs the shared way took less time in the scenes at the screens' own size on both, and none was slower. With a 5K screen the gain is small on one of them: that is T1803's. The figures are not public.
- 2026-12-26T22:54Z done

## Result

Several blurred windows share their steps on the graphics card. Both real machines have read it, each blur alone and shared by turns: with three and eight blurs the shared way took less time at the screens' own size, and no scene was slower. With a 5K screen one machine gains little, which goes on in T1803.
