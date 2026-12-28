---
id: T2361
title: Installer: our start-up keys go into the computer
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-28
updated: 2026-12-28T11:49Z
parent: T1558
---

## Goal

The installer puts our start-up keys into the computer, so that the computer starts only systems that we signed.

It is the third stage of the installer's design (T1558, D428; spec 21, section 7.1). The first two are built. Without this one a computer has to run with Secure Boot off.

First for a computer that is all ours, then for one with Windows beside it, which keeps Microsoft's certificates too (D463).

The real keys do not exist yet. It is built and tested with test keys.

## Done when

- [ ] A page says what is written, in which order, what each power cut leaves, and how a person gets back
- [ ] On virtual firmware the installer writes the keys, and the computer then starts our system and refuses another one
- [ ] With Windows beside it, both start
- [ ] Read by both outside readers before it lands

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
