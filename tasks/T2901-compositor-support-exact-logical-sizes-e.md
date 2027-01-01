---
id: T2901
title: Compositor: support exact logical sizes (e.g. 1440x900) in shrink scaling mode
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-31
updated: 2026-12-31T09:16Z
---

## Goal

In shrink scaling mode, the compositor currently quantizes the requested scale to 120ths upfront (matching wp_fractional_scale_v1), even though clients in shrink mode are only told the next integer scale (e.g. 2.0 / 240) and xdg-output carries plain integer logical dimensions. Because 120 is not divisible by 9, Apple's default 1440x900 logical size on a 2560x1600 laptop panel (scale 16/9 = 1.7777...) rounds to 213/120 = 1.775 (1443x902), and 1680x1050 rounds similarly.

Owner, 2026-12-30 (M1 Air on Image 34, comparing exact vs shrink scaling):

Ok yes, I want to try shrink mode with the exact resolution Apple uses to see how it feels.

Allow shrink mode (via set_scale and compositor scaling state) to target an exact logical resolution such as 1440x900 on a 2560x1600 panel (composed at 2x = 2880x1800 and downscaled to 2560x1600 in one pass), without forcing 1/120 scale quantization when way='shrink'.

## Done when

- [x] Allow shrink mode in desktop/compositor/src/scale.rs and set_scale to target an exact logical resolution (e.g. 1440x900 -> 2880x1800 -> 2560x1600 on M1 Air) without 120ths rounding.
- [ ] Verify with compositor scale checks and let the owner compare exact 1440x900 shrink mode on the M1 Air.

## Log

- 2026-12-31T07:55Z assigned: t2901-exact-shrink
- 2026-12-31T08:01Z Built the size form (set_scale logical, shrink way, kept in screen-size.json) with a step exact_size; pushed, hosted checks started on arm64 and x86_64.
- 2026-12-31T08:59Z Done on kit/t2901-exact-shrink at c82d49d2b1. Hosted, arm64 and x86_64: clippy clean, 813 tests, the exact_size step green on pixman and GLES (runs 52934006663, 52934022269), red on the old sources; the older scale steps green (runs 52930870970, 52930897519). Waits for the coordinator to land it and for the owner to try it on the M1.
- 2026-12-31T09:00Z checked: Allow shrink mode in desktop/compositor/src/scale.rs and set_scale to target an exact logical resolution (e.g. 1440x900 -> 2880x1800 -> 2560x1600 on M1 Air) without 120ths rounding.
- 2026-12-31T09:00Z Read by the coordinator: c82d49d2b1 on kit/t2901-exact-shrink. A 2560x1600 screen can be exactly 1440x900 or 1680x1050 points in shrink mode; nothing changes until a size is asked for. Its checks are green on both processors, on hosted machines only.
  - The Mac coordinator has the commit and the steps for a trial on the M1 Air.
  - Not tried yet: a real graphics chip, two screens side by side, what it costs in watts. The locked screen is still drawn for 1.775 and scaled a little.
- 2026-12-31T09:00Z Joined to the 85th desktop build, which is meant for image 36. Its whole run on both processors comes with that build's last one.
- 2026-12-31T09:16Z assigned: kit-coordinator
- 2026-12-31T09:16Z In the 85th desktop build, whose last whole runs on both processors are going now. It reaches main when they are green.
