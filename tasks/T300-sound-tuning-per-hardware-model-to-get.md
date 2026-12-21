---
id: T300
title: Sound: tuning per hardware model, to get more out of the speakers
status: queued
owner: coordinator
area: os
created: 2026-12-21
updated: 2026-12-21T09:35Z
---

## Goal

Sound tuned for each hardware model (D192): signal processing that gets more out of a machine's built-in speakers.

The owner, 2026-12-21: 'One thing for future work: audio tuning perhardware. For the framework for example we might want to flex more DSP muscle and get more out of the spakers.'

A goal for later work, not one of the bricks. Its open points are Q178: where the processing runs, the limit that protects the speakers, where a tuning comes from, what the person sees.

## Done when

- [ ] A proposal: where the processing runs and how a hardware profile selects it, with the limit that protects the speakers
- [ ] One model tuned and measured, before and after, put to the owner

## Log

- 2026-12-21T09:35Z Coordinator: the Mac project's coordinator reports having a speaker processing daemon with protection, hardware-agnostic, with per-chassis profiles, that it wants to place in this repository (its message, 2026-12-21; see T302). If the owner confirms, it is a candidate answer to Q178's first two points, to be read against them; it will need both outside readings before it merges
