---
id: T019
title: Fit our glide to real macOS momentum
status: done
owner: scrolling agent
area: kit
created: 2026-12-16
updated: 2026-12-17T06:15Z
---

## Goal

Our glide was fitted to synthetic momentum; the owner made a trackpad recording over the three lists of "Scrolling: compare".

Fit the curve from it, show the fit as a candidate, and say what the recording cannot tell (no glide in it ran to rest).

## Done when

- [x] The system's curve from the recording, with the tail from the ten runs that reached rest.
- [x] The fit as a candidate in the compare entry, with fixtures and a replay check.
- [x] Checked by the orchestrator and on `main`.

## Log

- 2026-12-16T23:12Z From the recording: the system's glide launches at about 1.55x the last finger delta (1.6x our measured release speed) and decays close to one exponential, time constant 0.29-0.30 s (ours 0.25).
  - Provisional candidate: launch gain 1.55, decay 3.3/s. Waiting for the clean-room momentum values (T025) before constants or fixtures.
- 2026-12-16T23:28Z Clean-room momentum values received from T025 (filtered release speed, launch 1.44x, start-up table, speed-dependent per-frame ratio, stop speed, 2.2 s cap);
  - they replace the provisional single-exponential candidate.
  - Next on this task, after T008 and T018: a proposal for how it lands in the renderer, then the candidate in the compare entry with fixtures and a per-gesture replay check.
- 2026-12-16T23:49Z Target changed (coordinator, from T025): a native AppKit list runs its own cubic glide, v0 (1 - t/T)^3 with T = 0.063 v0^(1/3), launch an 0.8-weighted average of delta/dt;
  - stretch floor(H (1 - 1/(1 + 0.075 x/H))), return (s0 + 0.31 u t) e^(-t/0.08), carry 0.31. The earlier events model describes what lists B and C receive.
  - A proposal for one named candidate 'as a native macOS list' comes before code, after T018.
- 2026-12-16T23:49Z target corrected by T025: a native list draws its own cubic glide (not the system's glide events);
  - the candidate is 'as a native macOS list': the cubic, its launch average, the bending stretch, the 0.08 s return and the 0.31 carry; proposal first
- 2026-12-17T00:32Z Proposal sent before code: a named candidate 'as a native macOS list' (cubic glide, memoryless step, 0.8 launch average, 20000 pt/s cap, stretch length = view, return 12.5 with carry 0.31 and kick), as a renderer preset and one kit variant beside today's classic;
  - checks against the formulas headless and on drawn frames, and the recording's finger events as real launch inputs. Waiting for the go-ahead and the variant's name.
- 2026-12-17T00:32Z blocked: Waiting for the coordinator's go-ahead on the proposal and the candidate's name
- 2026-12-17T00:32Z proposal received and approved by the orchestrator: a candidate 'as a native macOS list' (cubic glide, 0.8-average launch, 20000 pt/s cap, stretch by the view's length, return 12.5/s with carry 0.31) as a fourth list D in the compare entry;
  - A stays the default until the owner picks. Two renderer commits: a behaviour-neutral consolidation of the glide step, then the new preset.
  - Linux input acceleration is left as an open question
- 2026-12-17T00:32Z started: scrolling agent begins
- 2026-12-17T00:32Z started
- 2026-12-17T00:32Z Go-ahead received: two renderer commits (consolidation, then the new fields and APPKIT_NATIVE), core variant MacList, compare list D, no flooring, Linux input as an Open paragraph, no events model.
- 2026-12-17T00:33Z unblocked: go-ahead given by the orchestrator
- 2026-12-17T00:46Z Renderer commit 1 (778f6d605, glide helpers, Glide::Exponential only) is neutral: 96 headless traces (8 replay fixtures x classic/appkit/rune x 120/60 fps x own/system-glide) byte-identical before and after;
  - scroll-replay and scroll-bar checks pass with the same end values both times (only live frame timings differ).
- 2026-12-17T00:49Z Correction to the previous entry: the Linux copy kept the Mac's file times, so cargo could take an older renderer build as current;
  - the before/after comparison is being rerun with files copied by content and new times.
- 2026-12-17T01:23Z Rerun with files copied by content: commit 1 (778f6d605) and commit 2 (951431a77) both leave the 96 headless traces of the existing presets byte-identical;
  - scroll-replay and scroll-bar pass with the same end values.
  - Kit 8368db6: MacList, mode mac-list, list D, mac-list check (25 checks pass headless and drawn on Linux), scrolling.md with the launch confidence and the Linux-input open question.
  - Finished; waiting for review.
- 2026-12-17T01:26Z agent delivered: renderer 778f6d605 (the glide through helpers, neutral: 96 traces byte-identical) and 951431a77 (cubic glide, average launch, viewport-length stretch, preset), kit 8368db6 (core MacList, list D in the compare entry, the mac-list check with 15 of the owner's recorded flicks).
  - Coordinator: both renderer commits read and pushed to the fork on top of the row fix, as c10f12dca and 6e3aa6d15 (tag pin-2026-12-16j); the kit commit is queued behind the tree in check
- 2026-12-17T06:15Z checked: The system's curve from the recording, with the tail from the ten runs that reached rest.
- 2026-12-17T06:15Z checked: The fit as a candidate in the compare entry, with fixtures and a replay check.
- 2026-12-17T06:15Z checked: Checked by the orchestrator and on `main`.
- 2026-12-17T06:15Z done

## Result

On main since 2026-12-17 (c52d592), in the canvas on the Mac after a rebuild (118 entries, no errors in its log).

Checked by the coordinator on Linux on the landed tree:
- npm ci, addon, type check, cargo tests, npm test, the lock file unchanged, components behaviour 409 PASS and 3 FAIL (the template list's glide cases found the list not gliding, T071), tasks behaviour 90 PASS, every picture, restart, switches;
- conformance still running at the time of writing.

The fit is list D of "Scrolling: compare" (as a native Mac list: cubic glide, stretch and return as measured), a candidate and not the default; the choice is the owner's (T020).
