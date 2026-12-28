---
id: T2361
title: Installer: our start-up keys go into the computer
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-28
updated: 2026-12-28T10:45Z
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
