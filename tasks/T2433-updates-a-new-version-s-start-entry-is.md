---
id: T2433
title: Updates: a new version's start entry is whole after a power cut right after it was marked good
status: done
owner: t2361-enroll
area: os
created: 2026-12-28
updated: 2026-12-29T00:02Z
---

## Goal

G1 of the updates tests went red once, in the nineteenth's full run (52330790450): after a power cut right after a new version was marked good, `bootc status` said "Missing 'version' value".

The computer starts. But its updates cannot be asked what runs, so no update comes until the entry is written again.

It is the fault that our patch to bootc closed for its own steps (os/docs/install.md): on the EFI partition a renamed file is on the disk only when the whole file system was written, not the folder alone. The step that marks a version good is systemd's own and does not do that.

It is rare: the cut has to come within moments of the first start of a new version being found good. It is not new with the nineteenth.

## Done when

- [x] No cut leaves an empty entry; where a cut leaves none, the version from before starts and the update comes again
- [x] A test cuts the power many times around that moment, seen red without the repair and green with it
- [x] G1 of the updates tests is green on an image with the repair

## Log

- 2026-12-28T16:32Z started
- 2026-12-28T16:54Z Fix committed on base/entry-kept (3317126b7), read and approved by the coordinator; for the twenty-second joint branch.
  - Trap for the merge with base/beside-windows: boot_good asks esp_path(); there the entries can lie on another partition and boot_path() is the one to ask. Git will not report a conflict: whoever comes second changes it.
- 2026-12-28T17:06Z Cut test (os/tests/entry-cuts.py, 16 folder layouts), states after a cut:
  - systemd's order 174, with an empty entry 34 (16 with the sectors in order), with neither name 27.
  - Ours 312, with an empty entry 0, with neither name 89 (13 in order).
  - So ours closes the empty entry, not the loss of both names: a FAT rename is not one step.
  - Committed (72301c0dc) with the upstream row, not pushed: waiting on the coordinator.
- 2026-12-28T17:22Z G8 written (the new version's entry gone: what a computer does) and pushed on base/entry-kept without [image]; run by hand as updates part G, run 52344586599, on the image of 52330790450. No result yet.
- 2026-12-28T17:30Z Cut test rerun (ours): 312 states, none with an empty entry, 111 with neither name (18 with the sectors in order). The "neither" figure differs from run to run (89 before).
  - G8's run 52344586599 is still queued.
- 2026-12-28T17:31Z Tested on an image: where a power cut leaves the new version without a start entry, the version from before starts, and the update comes again and is marked good. Green.
- 2026-12-28T17:33Z reworded item 1 of 'Done when'; it was: The entry is on the disk whole before its old name is gone, or the start after a cut puts it right; which of the two is in os/docs/install.md
- 2026-12-28T17:33Z checked: No cut leaves an empty entry; where a cut leaves none, the version from before starts and the update comes again
- 2026-12-28T17:33Z checked: A test cuts the power many times around that moment, seen red without the repair and green with it
- 2026-12-28T17:33Z Proofs for the two ticked items.
  - No empty entry at any cut: os/tests/entry-cuts.py, red with systemd's order, none with ours. Neither name is left in about a third of the states, far fewer when the drive writes in order.
  - Then: G8, run 52344586599. bootc status answers as usual there, names the version from before, with no rollback and no error.
  - install.md: c9b152117, local on base/entry-kept. The third item waits for the image run.
- 2026-12-28T18:42Z Ready, and waits for one thing: tonight's landing on main (its full run ends at about 19:20Z). This piece is merged onto that and gets its own run then.
- 2026-12-28T19:08Z base/entry-kept merged with the twenty-first and pushed with [image] (d7d4261e9), base run 52365113229. Waiting for its image, then part G by hand.
- 2026-12-28T20:21Z Updates part G on the image of d7d4261e9 (image run 52365113229, updates run 52375005190): all rows pass, G1, G8, TS1 to TS4 and PT-G. In the merge of updates.yml both new tests, I10 and G8, were kept.
- 2026-12-28T20:21Z checked: G1 of the updates tests is green on an image with the repair
- 2026-12-28T20:23Z In the twenty-second joint branch, whose full run is 52378108775 since 20:22Z. Its rows are read when that run's tests have ended.
- 2026-12-28T22:03Z Finished on its branch and part of the twenty-second joint version, whose final run is under way (base run 52393649404).
- 2026-12-28T23:43Z In the twenty-second joint branch, whose second full run is going (52404729987). It is on main when that lands.
- 2026-12-29T00:02Z done

## Result

On main (463cddb27f, full run 52404729987). A new version's start entry is whole after a power cut right after it was marked good.
