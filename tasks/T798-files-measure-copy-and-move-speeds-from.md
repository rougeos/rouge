---
id: T798
title: Files — Measure copy and move speeds from actual progress
status: in-progress
owner: Files transfer progress agent
area: apps
created: 2026-12-23
updated: 2026-12-23T12:23Z
parent: T797
---

## Goal

Use one transfer ID across all presentations. Measure completed bytes over monotonic time. Calculate a recent rate per transfer and a total across simultaneous transfers without counting a popped-out transfer twice. Make transitions between discovery, byte copying, finalizing and completion explicit.

## Done when

- [ ] Exercise bursts, zero bytes, unknown totals, idle stalls, clock irregularities, failures and completion. Avoid fake percentages or speeds during same-volume rename. Measure updates with a bounded history.
- [ ] Demonstrate actual byte counts from a generated local copy and an instant move in an isolated directory. Check cancellation, existing targets and loss of a source without touching personal files. Keep production filesystem policy with Kit.

## Log

- 2026-12-23T12:19Z started: Measuring Files transfer progress separately from the T797 presentation and the T800 filesystem work.
- 2026-12-23T12:20Z Agreed on one observation format with T797 and the Apps coordinator.
  - Each transfer has an ID, phase, written byte count and optional total. Presentation details stay separate.
  - A same-volume rename has no byte total, fraction or rate. A measured stall can report zero.
- 2026-12-23T12:21Z Using a two-second rate window with samples combined in 100 ms intervals. Elapsed time starts with the first copying sample.
  - The final byte measures data written. Only a completed phase reports success.
- 2026-12-23T12:22Z The meter now keeps one history per transfer ID. The two-second smoothing window is a trial.
  - Individual rates remain available if a new copy has too little information for a combined speed.
- 2026-12-23T12:23Z The first Files TypeScript check passed using the existing workspace dependencies.
