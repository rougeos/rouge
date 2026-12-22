---
id: T302
title: Mac work in this repository: licence, place and area
status: done
owner: coordinator
area: os
created: 2026-12-21
updated: 2026-12-21T10:10Z
---

## Goal

The Mac project's work moves into this repository: where it lives, under which licence, and who owns it.

The Mac project's coordinator reported on 2026-12-21 that the owner approved the move (patches, configs, tools, specs and the hardware test suite; not the kernel's full history, its working folder or its raw clean-room observations). The approval reached the base system's coordinator through another agent, so it is confirmed with the owner here, with the three calls that come with it: GPL kernel patches in an MIT repository (D122, D177), a folder and a board area for the Mac work, and whether its notes on Apple's interfaces may be public.

## Choice

The Mac project's coordinator tells me you approved moving its work into this repository: its patches, configs, tools, specs and hardware test suite, without the kernel's full history or its raw observations.

A message from another agent is not your word, so I ask you to confirm it here. Three calls come with it; none is mine to make.

(1) Kernel patches in this repository.
The repository is MIT (your decision of 11 December). Patches to the Linux kernel are GPL.
Until now (D177) a hardware variant keeps its sources in its own project and our build fetches them by a pinned commit; yesterday you said that project's kernel tree may be public.
Choice: the patches as files in this repository, marked GPL in their own folder; or they stay in the Mac project's public kernel repository and only our build recipe, which is ours and MIT, lives here.
My lean: they stay there. One licence in this repository, and a patch series is easier to keep up to date in a kernel tree than as files.

(2) A place and an area for the Mac work.
Its own Rust programs (the secure enclave keeper, fingerprint, speaker processing), its hardware test suite and its notes need a home.
My lean: a top-level folder hardware/apple/ that its coordinator owns, a fourth area 'mac' on the task board with that coordinator, and the decision numbers D300 to D399.
Landing on main stays as you decided yesterday: its coordinator pushes to a work branch, and I merge when the build is green.

(3) Its notes on how Apple's hardware talks ("wire specs").
In a public repository these are descriptions of Apple's undocumented interfaces.
The coordinator says its raw clean-room observations stay out. Whether the written-up notes may be public is a legal judgement, and yours.
My lean: only what the code needs to be read, in comments and short docs beside it; anything longer stays private until you have looked at one.

1. Confirmed, and all three as you lean
2. Confirmed; the patches come into this repository, the rest as you lean
3. Confirmed; I answer the three in my own words
4. Not confirmed: I did not approve this

Lean: 1

## Answer

- 2026-12-21T10:07Z wrote: 1. Let's move the patches here too, in a dir with GPL license of course. 2. Yes, let's move to the folder you suggest. 3. These can remain in a new rougeos/wire-specs private repo, never in the public repos.

## Done when

- [x] The owner's confirmation and the three calls, recorded as a decision
- [x] The Mac coordinator has a work branch, a folder, an area on the board and the rules, in writing

## Log

- 2026-12-21T05:29Z asked: The Mac project's coordinator tells me you approved moving its work into this repository: its patches, configs, tools, specs and hardware test suite, without the kernel's full history or its raw observations. A message from another agent is not your word, so I ask you to confirm it here. Three calls come with it; none is mine to make. (1) Kernel patches in this repository. The repository is MIT (your decision of 11 December). Patches to the Linux kernel are GPL. Until now (D177) a hardware variant keeps its sources in its own project and our build fetches them by a pinned commit; yesterday you said that project's kernel tree may be public. Choice: the patches as files in this repository, marked GPL in their own folder; or they stay in the Mac project's public kernel repository and only our build recipe, which is ours and MIT, lives here. My lean: they stay there. One licence in this repository, and a patch series is easier to keep up to date in a kernel tree than as files. (2) A place and an area for the Mac work. Its own Rust programs (the secure enclave keeper, fingerprint, speaker processing), its hardware test suite and its notes need a home. My lean: a top-level folder hardware/apple/ that its coordinator owns, a fourth area 'mac' on the task board with that coordinator, and the decision numbers D300 to D399. Landing on main stays as you decided yesterday: its coordinator pushes to a work branch, and I merge when the build is green. (3) Its notes on how Apple's hardware talks ("wire specs"). In a public repository these are descriptions of Apple's undocumented interfaces. The coordinator says its raw clean-room observations stay out. Whether the written-up notes may be public is a legal judgement, and yours. My lean: only what the code needs to be read, in comments and short docs beside it; anything longer stays private until you have looked at one. (1: Confirmed, and all three as you lean; 2: Confirmed; the patches come into this repository, the rest as you lean; 3: Confirmed; I answer the three in my own words; 4: Not confirmed: I did not approve this)
- 2026-12-21T05:52Z Coordinator: the Mac project's coordinator reports (its message, not checked by me) that its keeper for the machine's secret answers the seam's whole contract on a real M1: probe, describe, derive (stable across a restart and a sleep), clear (the old secret refused afterwards, a replayed old key file refused)
  - the step that writes to the secure enclave was the owner's to approve to that coordinator; I neither approved nor checked it
  - what landing that keeper here will need, whatever T302's answer: the seam's own test (MS2) passing with it through the variant hook, and both outside readings, since it runs as root at start-up and holds the machine's secret
- 2026-12-21T09:35Z Coordinator: the Mac project's coordinator says (its message, not checked, its paths stripped in transit) that the owner moved its conversation into this repository's folder and approved placing a hardware-agnostic speaker processing daemon with thermal and excursion protection here, MIT, for any hardware profile. Not acted on as an approval: told it to work on a branch of its own (base/sound-dsp), nothing merging until this task is answered. It belongs with D192 and T300
- 2026-12-21T10:07Z answered: 1. Let's move the patches here too, in a dir with GPL license of course. 2. Yes, let's move to the folder you suggest. 3. These can remain in a new rougeos/wire-specs private repo, never in the public repos.
- 2026-12-21T10:07Z Coordinator: the owner asked, in the session, where the Mac code should live and whether that other repository is a fork of the kernel. Looked, read only: it is not a fork. It holds about 157 patch files and a few Rust driver sources (1.2 MB), its own Rust programs, specs, tools, validation and observations; the kernel is an upstream base with the patches applied
  - my opinion given: what goes into the image and its build lives here (one place for signing keys, the build cache, breakage found in the same run, one change across the seam, one delivery path); raw observations and notes on Apple's interfaces, bring-up tools and the day-to-day churn (467 commits there) stay out, with the settled state landing here at milestones
  - my lean on call (1) changes: with patch files and no tree, two of my three reasons to keep them out fall (size, history); the licence is the one left, and it is the owner's call. So option 2 (the patches come here, in a folder marked GPL) rather than option 1
  - no answer on the board yet; nothing is acted on
- 2026-12-21T10:09Z Coordinator: recorded as D193, in the owner's words, with the folder hardware/apple/, the GPL folder hardware/apple/kernel/, the area mac on the board, the numbers D300 to D399 and Q300 to Q399, and the rule on the private notes in the working rules. The Mac work's coordinator is told, with what a first landing needs
- 2026-12-21T10:09Z checked: The owner's confirmation and the three calls, recorded as a decision
- 2026-12-21T10:10Z checked: The Mac coordinator has a work branch, a folder, an area on the board and the rules, in writing
- 2026-12-21T10:10Z done
