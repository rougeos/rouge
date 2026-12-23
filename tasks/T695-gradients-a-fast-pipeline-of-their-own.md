---
id: T695
title: Gradients: a fast pipeline of their own in the renderer
status: queued
owner: coordinator
area: kit
created: 2026-12-23
updated: 2026-12-23T08:41Z
---

## Goal

A gradient's pixel costs over twice a flat color's on the graphics chip: flat fills have a fast pipeline of their own in the renderer, and gradients go through the general one.

Measured on T684, 2026-12-23: 2.9 ms against 1.3 ms for a full screen of 2880 by 1800. T684 makes gradients of three and more stops cost what two stops cost; this would make all of them cheaper.

It touches about ten files of our fork of the renderer, and each move to a newer upstream carries it. So it waits until something needs it.

## Done when

- [ ] What needs it is named, with its milliseconds, before any code
- [ ] Gradients draw through a pipeline of their own, every still equal byte for byte
- [ ] The gain is measured the way T684 did
