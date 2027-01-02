---
id: T3151
title: Fix M1 Air display brightness unresponsiveness and top-of-range refusal
status: queued
owner: mac-coordinator
area: mac
created: 2027-01-02
updated: 2027-01-02T00:16Z
---

## Goal

On the M1 MacBook Air, display brightness control can refuse changes near the top of the range and can stop changing physical screen brightness across the full range right after boot until the display powers off and wakes again. Investigate and fix both display backlight driver issues in our kernel fork (rev12, targeting Image 46 or later) and verify smooth, reliable physical brightness control across the full range from cold boot, after idle blank/wake, and after deep sleep.

## Done when

- [ ] Root-cause both the top-of-range refusal and the post-boot backlight unresponsiveness (fixed by display power-cycle) in the display driver.
- [ ] Land the kernel fix cleanly in our kernel fork (rev12) with unit/KUnit coverage and zero D193 issues.
- [ ] Verify physical screen brightness responds smoothly across the entire slider/key range (min to max) on the bare-metal M1 Air from cold boot, after idle blank/wake, and after deep sleep.
