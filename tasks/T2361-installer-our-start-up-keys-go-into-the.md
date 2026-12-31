---
id: T2361
title: Installer: our start-up keys go into the computer
status: in-progress
owner: t2361-enroll
area: os
created: 2026-12-28
updated: 2026-12-31T04:34Z
blocked: Needs a person beside a computer with a real Windows.
parent: T1558
---

## Goal

The installer puts our start-up keys into the computer, so that the computer starts only systems that we signed.

It is the third stage of the installer's design (T1558, D428; spec 21, section 7.1). The first two are built. Without this one a computer has to run with Secure Boot off.

First for a computer that is all ours, then for one with Windows beside it, which keeps Microsoft's certificates too (D463).

The real keys do not exist yet. It is built and tested with test keys.

## Done when

- [x] A page says what is written, in which order, what each power cut leaves, and how a person gets back
- [x] On virtual firmware the installer writes the keys, and the computer then starts our system and refuses another one
- [ ] With Windows beside it, both start
- [x] Read by both outside readers before it lands

## Log

- 2026-12-28T10:20Z started
- 2026-12-28T10:22Z The page for the coordinator is written (build/t2361/page.md): the order of the writes, what a power cut leaves, which certificates stay, the way back, the notices, what a virtual machine can show. No code. Three questions are with the coordinator.
- 2026-12-28T10:44Z The page is written and read by the coordinator.
  - The keys are written last, when the installation is complete, so that a cut always leaves a whole installation.
  - Both of Microsoft's certificates for cards stay when any card brings a driver of its own.
  - One thing is looked at once more before it goes to the owner: some computers may need a certificate of their maker to show a picture at all.
  - Stage 1 begins: a program of its own, on virtual firmware only.
- 2026-12-28T10:45Z A section on keeping the factory's certificates is added to the page (question A). Stage 1 starts next, from base/joint-17.
- 2026-12-28T11:40Z The program that writes our start-up keys is written and read by the coordinator; both outside readers have it. Its test on virtual firmware starts now, with a power cut between two writes added.
- 2026-12-28T11:40Z Pushed base/enroll-keys (5cd1e1a03) with a test case for a power cut between the writes. Run 52287294550 builds the image; the test on virtual firmware (part IK of the updates tests) is started on it afterwards.
- 2026-12-28T11:42Z Stage 1 is committed on base/enroll-keys (e405b1f75), not pushed: rouge-enroll with look, check and write; unit tests pass. The test on virtual firmware has not run yet.
- 2026-12-28T11:49Z Both outside readings of the program that writes our start-up keys are judged: the order of the writes stands, one round of repairs.
  - Each program's signature is checked in full before anything is written, and what the firmware has already withdrawn is looked at in every form.
  - A second run after an interruption sees that all is in place and says so.
  - Firmware that sorts its lists differently, or says only after a restart that the keys count, is understood.
- 2026-12-28T13:01Z The reading of the running test is prepared (every I10 row and the refused start's line).
- 2026-12-28T13:09Z assigned: t2361-enroll
- 2026-12-28T13:35Z I10's first run failed in the test itself (/var is new at each start). Repaired locally; its full unit run waits for the build machine's short slot.
- 2026-12-28T13:38Z I10 repair committed on base/enroll-keys, not pushed: unit tests 68 ok, red without it. Waits to be read.
- 2026-12-28T13:48Z check-sources names rouge-enroll's unit tests as not run off Linux (d97247550, not pushed).
- 2026-12-28T13:51Z Run 52307027760 green: I10 passes on virtual firmware; an unsigned boot loader is refused with Access Denied.
- 2026-12-28T13:51Z Run 52307027760, on virtual x86_64 firmware with throwaway keys. Proved:
  - In setup mode, look reads and writes nothing.
  - A boot loader that is not ours stops the write before anything is written.
  - After a cut before the platform key the computer starts, stays in setup mode, and a second run writes only that key.
  - No file was written during that run apart from the system's records.
  - The next start has Secure Boot on and starts our system.
  - An unsigned boot loader is refused: Access Denied.
  - Not proved:
  - What a person sees on the screen at that refusal.
  - A loader signed with another key, a refused kernel file, or a withdrawn key refused at start.
  - A cut during any other write, restoring factory keys, Windows beside it, ARM, a real computer.
  - The installer calling rouge-enroll: it does not yet.
- 2026-12-28T13:52Z Next piece noted for after the nineteenth: the installer's call of rouge-enroll, on T1619's engine. Not started.
- 2026-12-28T14:53Z Installer's call, step 1 (engine) committed on base/install-protects, not pushed, for the coordinator to read.
  - Unit tests: rouge-install 0 failed on the Mac; test_enroll 0 failed in rouge-base; check-sources 36 passed, 0 failed, 4 not run here.
  - Nothing calls it from the screens yet, and nothing ran on firmware.
- 2026-12-28T15:07Z Installer's call: older_off, --protect and the virtual-firmware test I19 (part IK) committed, not pushed.
  - I19 has not run: it needs an image of this branch.
  - rouge-enroll's new cases shown red on Linux with the name guard out (3 failed); 0 failed with it (72 checks).
  - Screen words proposed in build/t2361/words.md.
- 2026-12-28T16:47Z Waits on purpose: its agent repairs T2433 first (a start entry that can be empty after a power cut), and goes on here once the twentieth is on main.
- 2026-12-28T17:41Z Service and interface for the start-up keys (step 2 of the installer's plan) committed on base/protect-screens (f3bc7b487, on top of base/install-protects), not pushed, for the coordinator to read.
  - Unit tests of the installer's service and engine: 0 failed; check-sources 36 passed, 0 failed. No run on a stick.
- 2026-12-28T17:42Z The service's half of the installer's plan is read and approved. It writes keys only in a test image in a virtual machine so far. It goes out with the twenty-second joint branch; the screens' words follow with the installer's screens.
- 2026-12-28T18:42Z Ready, and waits for one thing: tonight's landing on main (its full run ends at about 19:20Z). This piece is merged onto that and gets its own run then.
- 2026-12-28T19:13Z The program that writes our start-up keys is on main (c679471ad, run 52346729081), tried on virtual firmware with throwaway keys. Left: the installer calls it, Windows beside it, a real computer.
- 2026-12-28T20:25Z main merged into base/protect-screens with no conflict and pushed (fda80be15, base run 52378509267). Parts I, IK, IC, IG and IS by hand once its image is up.
- 2026-12-28T20:25Z The branch has main in it and is on its image run (52378509267). The installer's parts run on that image next. For the landing: an install beside another system writes no start-up keys, and the installer's answer to the screens has to say so there.
- 2026-12-28T21:27Z Updates run 52382774682 on fda80be15: I, IC, IG, IS and I10 pass; I20 and PT-IK fail. The one failed check in I20 is a wait of 240 s that ran out: with the disk alone the test firmware asked the network first, about 260 s a start. A test-only fix is committed locally, waiting to be read.
- 2026-12-28T21:27Z 0f4a8bcf51 read and pushed; part IK runs again as updates run 52389173817 on the image of 52378509267.
- 2026-12-28T22:19Z Updates run 52389173817 green (IK again, 3 of 3): rouge-install --protect writes the keys, the installed system starts with Secure Boot on, a loader that somebody else signed is refused, a cut before the platform key is finished by the next run. On virtual x86_64 firmware with throwaway keys; not through the screens.
- 2026-12-28T22:19Z checked: On virtual firmware the installer writes the keys, and the computer then starts our system and refuses another one
- 2026-12-28T22:19Z Committed on base/protect-screens (d1ab234f58, not pushed): the installer's plan has a protection field, 'not offered' where another system stays on a disk that is not erased, or one that cannot be told. Unit tests 0 failed, red with the check taken out (4); check-sources 37 passed, 4 not run on the Mac.
- 2026-12-28T22:22Z Two more rows for I20 committed, not pushed, not run yet: a second installation over our keys writes nothing; the power cut after the installation and before any key is written. check-sources 37 passed, 4 not run on the Mac.
- 2026-12-28T22:28Z Open: a small USB stick or a data disk plugged in turns start-up protection off (a disk whose contents are not known counts as one that may hold a system). To be looked at again before real computers.
- 2026-12-28T22:28Z Committed, not pushed: what an installation erases decides which systems stay, so into given partitions none is offered; a test for a system that arrives between the plan and the start. Both red with their lines taken out; check-sources 37 passed, 4 not run on the Mac.
- 2026-12-28T22:43Z Updates run 52398479437 (ec3c68ee58, virtual x86_64 firmware, throwaway keys) green. A second installation over our keys wrote nothing (84 s after the row before it). A cut before the writes: the installed system starts, in setup mode, nothing written (102 s).
- 2026-12-28T22:43Z Same run: I20 passes whole, about 10 minutes; I10 passes, about 2 minutes after its first check line. Nothing new to tick: item 2 already is, Windows beside it is not shown.
- 2026-12-29T00:18Z blocked: In the twenty-third joint branch, whose first full run is under way.
- 2026-12-29T00:18Z checked: Read by both outside readers before it lands
- 2026-12-29T05:19Z On main with the twenty-third joint branch (145881156f), after its full run 52448023589. The points still open above stay open.
- 2026-12-31T04:34Z checked: A page says what is written, in which order, what each power cut leaves, and how a person gets back
- 2026-12-31T04:34Z blocked: Needs a person beside a computer with a real Windows.
