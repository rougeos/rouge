---
id: T899
title: Power modes for the battery menu
status: queued
owner: os-coordinator
area: os
created: 2026-12-23
updated: 2026-12-23T16:14Z
parent: T197
---

## Goal

The battery menu's power modes: a service of the image that sets the processor's mode, asked for by the person in front (T197, step 6). power-profiles-daemon is the candidate: it is not in freedesktop-sdk, so it is an element of ours.

## Done when

- [ ] The chosen mode reaches the processor on the lab machine
- [ ] A person in the background is refused

## Log

- 2026-12-23T16:14Z OS coordinator: comes before T897 now, because it needs no answer of the owner's. The same agent takes it as soon as T896 only waits.
  - The mode is not remembered over a restart for now: whether it should be is one of the later questions of T197.
