---
id: T2605
title: Memory: downloading and installing apps in the background neither slows the desktop nor escapes the memory guard
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-29
updated: 2026-12-29T12:20Z
---

## Goal

The services that download and install apps now stand with the desktop's own services, because what stands with the apps is offered to the person to end when memory runs out (T2592).

But the desktop's services come first for the processor and are never paused. A large download that is unpacked may then take processor time from the app in front, and more memory than such work should have.

A place of its own, between the two, is one way: normal weight, a limit on memory, and never shown to the person as an app.

## Done when

- [ ] Measured on an image: what an install of a large app does to the app in front, and how much memory it takes, before and after
- [ ] Such work has normal weight or less, and a limit; the memory guard may pause it first and never offers it to the person
- [ ] A row on an image holds both

## Log

- 2026-12-29T12:20Z started
