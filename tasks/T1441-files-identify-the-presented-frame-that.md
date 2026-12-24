---
id: T1441
title: Files — Identify the presented frame that first shows the requested rows
status: queued
owner: coordinator
area: kit
created: 2026-12-24
updated: 2026-12-24T12:24Z
parent: T1438
---

## Goal

Apps needs to distinguish the first frame of an installed Files window from the first frame with the right folder contents. On 80 x86_64 activations the G8 summary recorded timing and a renderer label. Neither reveals the visible rows.

In a generated Home, arm a test observation before cold activation and follow a current marker and an old marker. The drawn row record lacks a renderer frame sequence. Checking the visible rows only after the window appears can miss the first frame.

## Done when

- [ ] Provide a test-only way to match the first drawn rows to actual presentation feedback by frame and to the activation clock. Document where the times start and the limits of the measurement. Keep ordinary launches and their timing unchanged.
- [ ] Demonstrate a cold and a warm open with generated entries. Show that an initially absent or old row would be distinguished from an immediate correct listing. Tell Apps and OS how to reuse the observation without recording personal paths.
