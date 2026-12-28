---
id: T2361
title: Installer: our start-up keys go into the computer
status: queued
owner: os-coordinator
area: os
created: 2026-12-28
updated: 2026-12-28T10:18Z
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
