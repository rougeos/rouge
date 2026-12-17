---
id: T019
title: Fit our glide to real macOS momentum
status: queued
owner: scrolling agent
area: kit
created: 2026-12-16
updated: 2026-12-16T23:49Z
---

## Goal

Our glide was fitted to synthetic momentum; the owner made a trackpad recording over the three lists of "Scrolling: compare". Fit the curve from it, show the fit as a candidate, and say what the recording cannot tell (no glide in it ran to rest).

## Done when

- [ ] The system's curve from the recording, with the tail from the ten runs that reached rest.
- [ ] The fit as a candidate in the compare entry, with fixtures and a replay check.
- [ ] Checked by the orchestrator and on `main`.

## Log

- 2026-12-16T23:12Z From the recording: the system's glide launches at about 1.55x the last finger delta (1.6x our measured release speed) and decays close to one exponential, time constant 0.29-0.30 s (ours 0.25). Provisional candidate: launch gain 1.55, decay 3.3/s. Waiting for the clean-room momentum values (T025) before constants or fixtures.
- 2026-12-16T23:28Z Clean-room momentum values received from T025 (filtered release speed, launch 1.44x, start-up table, speed-dependent per-frame ratio, stop speed, 2.2 s cap); they replace the provisional single-exponential candidate. Next on this task, after T008 and T018: a proposal for how it lands in the renderer, then the candidate in the compare entry with fixtures and a per-gesture replay check.
- 2026-12-16T23:49Z Target changed (coordinator, from T025): a native AppKit list runs its own cubic glide, v0 (1 - t/T)^3 with T = 0.063 v0^(1/3), launch an 0.8-weighted average of delta/dt; stretch floor(H (1 - 1/(1 + 0.075 x/H))), return (s0 + 0.31 u t) e^(-t/0.08), carry 0.31. The earlier events model describes what lists B and C receive. A proposal for one named candidate 'as a native macOS list' comes before code, after T018.
- 2026-12-16T23:49Z target corrected by T025: a native list draws its own cubic glide (not the system's glide events); the candidate is 'as a native macOS list': the cubic, its launch average, the bending stretch, the 0.08 s return and the 0.31 carry; proposal first
