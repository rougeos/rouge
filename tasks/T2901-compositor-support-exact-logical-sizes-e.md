---
id: T2901
title: Compositor: support exact logical sizes (e.g. 1440x900) in shrink scaling mode
status: done
owner: kit-coordinator
area: kit
created: 2026-12-31
updated: 2027-01-02T07:47Z
priority: high
---

## Goal

In shrink scaling mode, the compositor currently quantizes the requested scale to 120ths upfront (matching wp_fractional_scale_v1), even though clients in shrink mode are only told the next integer scale (e.g. 2.0 / 240) and xdg-output carries plain integer logical dimensions. Because 120 is not divisible by 9, Apple's default 1440x900 logical size on a 2560x1600 laptop panel (scale 16/9 = 1.7777...) rounds to 213/120 = 1.775 (1443x902), and 1680x1050 rounds similarly.

Owner, 2026-12-30 (M1 Air on Image 34, comparing exact vs shrink scaling):

Ok yes, I want to try shrink mode with the exact resolution Apple uses to see how it feels.

Allow shrink mode (via set_scale and compositor scaling state) to target an exact logical resolution such as 1440x900 on a 2560x1600 panel (composed at 2x = 2880x1800 and downscaled to 2560x1600 in one pass), without forcing 1/120 scale quantization when way='shrink'.

## Choice

Your account on the M1 Air now shows exactly 1440x900, the size Apple uses. Before, it was 1280x800. It stays after a restart.

Try it for a while, above all with small text. There is more room on the screen and everything is a little smaller. The picture is drawn larger and then made smaller, so text may look a touch softer than before.

It costs next to no power: 0.02 W more at rest and 0.07 W more while a window is dragged, with no late picture.

The locked screen is not fitted to this size yet, so it is scaled a little. If this becomes the default, that is repaired with it.

Shall 1440x900 be the default on the M1 Air, for every account?

1. Yes, 1440x900 as the default on the M1 Air
2. No, 1280x800 stays the default; I keep 1440x900 in my account
3. No, back to 1280x800 for me too

## Answer

- 2027-01-02T07:45Z option 1: Yes, 1440x900 as the default on the M1 Air; Yes this looks good. Let's keep it like this for now. I haven't fully decided between exact scaling vs shrink, so let's keep both possible, but for now, let's design our settings around shrink, with each size matching a real world resolution that we then shrink to the physical display.

## Done when

- [x] Allow shrink mode in desktop/compositor/src/scale.rs and set_scale to target an exact logical resolution (e.g. 1440x900 -> 2880x1800 -> 2560x1600 on M1 Air) without 120ths rounding.
- [x] Verify with compositor scale checks and let the owner compare exact 1440x900 shrink mode on the M1 Air.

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
- 2027-01-01T19:26Z The owner, 2027-01-01, through the lead: 'Yes', to having exactly 1440x900 in the owner's own account on the M1 Air, to try how it feels and decide whether it becomes the default there.
  - The Mac coordinator sets it after the apps' checks and the readings at rest on image 42, and reads the watts before and after. The way back is one command
- 2027-01-01T19:58Z M1 Air, image 42, in the owner's account since 19:57Z: exactly 1440x900, drawn at 2880x1800 and made smaller; it is kept after a restart. The whole machine's power at the same brightness, before (1280x800, exact) and after: at rest 4.46 and 4.48 W; dragging a window 5.22 and 5.29 W, both at 59 pictures a second and none late. So it costs next to nothing
- 2027-01-01T19:58Z asked: Your account on the M1 Air now shows exactly 1440x900, the size Apple uses. Before, it was 1280x800. It stays after a restart. Try it for a while, above all with small text. There is more room on the screen and everything is a little smaller. The picture is drawn larger and then made smaller, so text may look a touch softer than before. It costs next to no power: 0.02 W more at rest and 0.07 W more while a window is dragged, with no late picture. The locked screen is not fitted to this size yet, so it is scaled a little. If this becomes the default, that is repaired with it. Shall 1440x900 be the default on the M1 Air, for every account? (1: Yes, 1440x900 as the default on the M1 Air; 2: No, 1280x800 stays the default; I keep 1440x900 in my account; 3: No, back to 1280x800 for me too)
- 2027-01-01T20:01Z priority: high
- 2027-01-02T07:45Z answered: option 1 (Yes, 1440x900 as the default on the M1 Air); Yes this looks good. Let's keep it like this for now. I haven't fully decided between exact scaling vs shrink, so let's keep both possible, but for now, let's design our settings around shrink, with each size matching a real world resolution that we then shrink to the physical display.
- 2027-01-02T07:47Z checked: Verify with compositor scale checks and let the owner compare exact 1440x900 shrink mode on the M1 Air.
- 2027-01-02T07:47Z The owner keeps it: 1440x900 is the default on the M1 Air, and the sizes in Settings are made this way for now (D285). The list, the default for every account and the locked screen are T3204.
- 2027-01-02T07:47Z done
