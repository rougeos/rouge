# macOS scrolling: values and formulas

This document lists the constants and laws macOS uses for scrolling, as the target for our own
scrolling. Each one was read from the system's own scrolling code and then checked against
behavior. The document holds values, formulas in our own notation, and how each was verified.
It holds no listings and no code from the system; those stayed in the macOS test VM. The
analysis was done under the owner's go-ahead for a clean-room reading of the system's scrolling
binaries. One agent read the code; the implementer works from this page alone.

All values come from macOS 27.0.1 (build 26A434), arm64, on the macOS test VM: a 1920 x 1200
display at scale 1 and 60 Hz, with no trackpad. Momentum is checked against the owner's
trackpad recording of 2026-12-16 (131 glides, 2664 frames of scroll events with phases). Every
AppKit check drove a real `NSScrollView` (our `akref` bench app, `kit/tests/bench/appkit/`) with
synthetic scroll events with phases (`gplay`), and read the drawn offset every frame.

Units: pt is a point; a frame is 1/60 s unless stated; "raw units" are the trackpad driver's own
units before the system's scroll acceleration.

## Summary

| Value | Number | Unit | Confidence | Verified how |
|---|---|---|---|---|
| Where trackpad momentum is made | the trackpad's HID service, below the window server | | high | read from the code |
| Glide event curve: frame interval | 1/60 | s | high | the system's curve code run in-process, re-implementation identical |
| Glide event curve: decay base at speed | 0.975 per 8 ms (tau 0.316 s) | | high | same |
| Glide event curve: harder braking below | 250 raw units/s, down to 0.91 per 8 ms | | high | same |
| Glide event curve: stop | first frame under 0.5 raw unit, or 2.2 s | | high | same; the recording's tails match the end pattern |
| Glide events in points: launch | 1.44 x filtered finger speed | | medium | recording, IQR 1.35 to 1.51 |
| Glide events in points: decay from frame 10 | r(v), 0.9175 to 0.963 per frame | | medium-high | recording, rms 0.86 pt/frame, 108 glides |
| Glide events in points: stop | about 0.7 | pt/frame | medium | recording, natural ends 0.65 to 1.7 |
| **What an `NSScrollView` draws after a flick** | its own glide: velocity v0 (1 - t/T)^3, T = 0.063 v0^(1/3) | s, pt/s | high (shape), medium-high (launch) | 10 scripted flicks, rms 0.35 to 0.65 pt over the whole glide; 22 real flicks, rms 0.13 to 0.68 pt |
| Its launch | exponential average of the finger's speed, newest weighted 0.2 | pt/s | medium-high | 22 real flicks on a native list: 1.00 of the average (p10 0.99, p90 1.04); our default since the owner's choice (T080) |
| AppKit glide duration at 1000 / 3000 pt/s | 0.63 / 0.91 | s | high | its own calculator run in-process, and live |
| Stretch under the fingers (trackpad) | H (1 - 1 / (1 + 0.075 x / H)), floored | pt | high | 59 held pulls at 3 view heights, 0 mismatches |
| Return after release | (s0 + 0.31 u t) e^(-t / 0.08 s) | pt | high | AppKit's own function, and live returns within a frame |
| ... after fingers lift past an end, u their speed | 0.88 of that term: (s0 + 0.273 u t) e^(-t / 0.08 s) | pt | medium-high | 37 real lifts on a native list, whole returns within a median 1.2 pt (T331); the cause was not found in the code |
| Velocity limit | 20000 | pt/s | high | read |
| Overlay scroller width | 15 (regular and small), 17 (mini) | pt | high | AppKit's own scroller, black-box |
| Knob | 6 wide, 3 from the outer edge | pt | high | black-box, matches screen captures |
| Track inset at each end | 3 | pt | high | black-box |
| Minimum knob length | 26 | pt | high | black-box at 6 track lengths |
| Knob length | max(26, floor(p x (L - 6))) | pt | high | black-box, 42 cases |
| Scroll bar fade timing | not found in code; the measured values stand | | | |
| Mouse wheel | not established; see "Not found" | | | |

## 1. Momentum after a trackpad flick

Two separate things happen after a flick, and the difference matters.

1. **The system sends glide events.** The trackpad's HID service (a plugin of the HID event
   system, below the window server and AppKit) computes the whole glide the moment the fingers
   lift. It is a precomputed list of per-frame deltas, which a timer then hands out. They reach
   every app as scroll events with a momentum phase, after the system's scroll acceleration has
   turned them into points. This is what the owner's recording holds.
2. **`NSScrollView` does not draw those deltas.** AppKit's scrolling (the concurrent, display-
   synced behavior, the default) takes the glide events only as a signal. On the first one it
   starts its own glide animation from a launch speed of its own. It keeps that animation until
   its own curve ends, or until the glide events end, whichever comes first. Section 1.2 has the
   evidence.

For Rouge: an app that should move like a native list follows 1.2. The glide events of 1.1
matter where we receive them from the system (our own apps on macOS, and the scroll events any
macOS app sees), and as a model of the device's momentum for Linux, where nothing below us
supplies one.

### 1.1 The glide events

#### Exact, in raw units

These were read from the code. A re-implementation gives the same integers as the system's own
curve code, run in-process in the VM, for launch speeds 3, 7.3, 20 and 60 raw units per frame.

- **Frame interval:** F = 1/60 s, whatever the display rate. When the dispatch rate differs
  from 60 Hz by more than 0.05 Hz, the 60 Hz curve is interpolated until the raw speed falls to
  320 units/s, and plain frames are used after that.
- **Decay:** let d be the current raw delta per frame and s = |d| / F its speed. The next delta
  is d x a, with a = b^(F / 0.008 s) (b is a decay per 8 ms):
  - b = 0.975 when s >= 250 units/s (a time constant of 0.316 s);
  - b = 0.975 - 0.065 (250 - s) / 250 below that, reaching 0.91 at s = 0.
  The factor is recomputed every frame from the current speed. The first delta sent is already
  decayed once: d1 = d0 x a(d0).
- **Rounding:** while a delta is 1 or more, it is rounded to the nearest whole unit, with
  halves rounded away from zero. Under 1 on both axes, the fractional deltas add up in a
  remainder, and the whole part of the remainder is sent. That gives the tail pattern
  1 1 1 0 1 1 0 1.
- **Stop:** the first frame whose computed delta is under 0.5 on both axes. That frame is
  still sent (as 0 or 1 from the remainder), and the end event follows. A glide lasts at most
  2.2 s in all.
- **Delta scale:** deltas are multiplied by (1/60 s) / (the device's frame interval). An
  interval under 0.001 s or over 0.1 s counts as 0.01 s. The fit to the recording gives a
  scale of 1.
- **Launch value:** the finger's filtered velocity at lift, per axis, updated on every trackpad
  frame with k = dt / 0.008 s:
  - when the filtered speed is below the new delta (speeding up), the new value is
    w x old + (1 - w) x new, where w = 0.25^k + (0.8^k - 0.25^k) x min(1, t / 0.4 s), and t
    is the time since the touch began;
  - when slowing down, w = 0.85^k;
  - an axis is zeroed when the delta changes sign, and the filter is reset after 0.1 s with
    no update.
  The filter holds onto the peak, which is why the launch exceeds the last finger delta.
- **Start threshold:** a glide starts only if the squared raw velocity is at least 25 (5 raw
  units per trackpad frame). If one axis is under a third of the other, the glide is locked to
  the larger axis.
- **A new touch** cancels the glide at once. **Repeated flicks:** nothing multiplies. In the
  recording, the first glide delta over the filtered finger speed is 1.45 after interrupting
  a glide and 1.40 otherwise.

#### In points (fitted to the recording)

Raw units become points through the device's acceleration table and the user's scroll-speed
setting. The VM has neither, so this part is fitted to the owner's recording. Here v is in
points per 1/60 s frame.

1. **Filtered finger speed G:** the filter above, run on every finger event, taking the
   event's delta as a speed in points per 1/60 s.
2. **Launch:** v0 = 1.44 x G (IQR of the ratio 1.35 to 1.51). If G is not available, use
   v0 = 1.50 x the last finger delta (IQR 1.37 to 1.65).
3. **Frames 0 to 9:** v_n = v0 x S_n(v0). Interpolate in log v0 between these rows. They come
   from the acceleration's history window filling up: slow and medium glides speed up first.

   | v0 (pt/frame) | S_0 | S_1 | S_2 | S_3 | S_4 | S_5 | S_6 | S_7 | S_8 | S_9 |
   |---|---|---|---|---|---|---|---|---|---|---|
   | 11 | 1.000 | 1.071 | 1.091 | 1.091 | 1.083 | 1.000 | 1.143 | 1.091 | 1.000 | 0.909 |
   | 29 | 1.000 | 1.120 | 1.167 | 1.172 | 1.150 | 1.103 | 1.235 | 1.162 | 1.083 | 1.000 |
   | 57 | 1.000 | 1.152 | 1.209 | 1.191 | 1.158 | 1.113 | 1.161 | 1.097 | 1.016 | 0.952 |
   | 82 | 1.000 | 1.103 | 1.125 | 1.090 | 1.051 | 1.013 | 1.026 | 0.987 | 0.917 | 0.846 |
   | 140 | 1.000 | 1.045 | 1.029 | 0.985 | 0.941 | 0.888 | 0.833 | 0.789 | 0.753 | 0.720 |
   | 182 | 1.000 | 1.018 | 0.971 | 0.917 | 0.866 | 0.822 | 0.740 | 0.701 | 0.673 | 0.643 |

4. **From frame 10:** v_{n+1} = v_n x r(v_n), where
   r(v) = 1 - [0.03653 + 0.04594 / (1 + (v / 75.13)^4.322)].
   That is 0.9175 per frame (5.16/s) up to about 30 pt/frame, 0.9301 at 60, 0.9531 at 100,
   0.9613 at 150, and 0.963 (2.25/s) at the top. At another frame interval dt, use
   r^(60 dt).
5. **Stop** when v falls under about 0.7 pt/frame (42 pt/s), and never later than 2.2 s.

**Residuals against the recording:**
- Step 4 alone, from frame 10: rms 0.86 pt/frame over 108 glides. The best single exponential
  gives 4.3 (r = 0.94).
- The whole glide from the recorded first delta (steps 3 and 4): median |error| 0.92 pt/frame;
  distance median +0.3%, IQR ±1.5%.
- Held out (the table fitted on even glides, tested on odd ones): distance IQR ±2.2%, median
  |error| 1.0 pt/frame.
- Fully predictive (launch from step 1): distance median +0.4%, IQR -3% to +11%.
- Our earlier single exponential (tau 0.30 s, launch 1.55 x the last delta): distance median
  -15%, IQR -25% to -2%.

### 1.2 The glide `NSScrollView` draws

- **Shape:** a cubic ease-out. With launch speed v0 (pt/s) and duration T:
  - velocity v(t) = v0 (1 - t/T)^3 for 0 <= t <= T;
  - position p(t) = (v0 T / 4) [1 - (1 - t/T)^4];
  - distance v0 T / 4;
  - T = 0.063 s x (v0 in pt/s)^(1/3). That gives 0.50 s at 500 pt/s, 0.63 at 1000, 0.79 at
    2000, 0.91 at 3000 and 1.15 at 6000.
  This was read from AppKit's default momentum calculator and checked by running that
  calculator in-process at 500, 1000, 2000 and 6000 pt/s.
- **Live check:** 10 scripted flicks of different speeds (`flick-a` to `flick-j` below). For
  each, the drawn offsets from the first glide event on were compared with the curve, fitting
  only v0. The rms was 0.35 to 0.65 pt over the whole glide on the clean runs (0.97 and 3.9 on
  two runs with a late first frame). Fitted launches ran from 700 to 5800 pt/s; durations from
  0.6 to 1.13 s.
- **Independent of the glide events:**
  - With glide events posted for 1.72 s, the view stopped at 0.90 s, where its own curve ends.
  - Glide events four times as large (`flick-e`, first event -100 instead of -20 or -50) did not
    scale the glide. A glide of -3 per event (`flick-i`) gave a normal glide of 2400 to
    3400 pt/s, set by the fingers.
  - When the glide events end early, the view stops at once: an end event 0.12 s in (`flick-c`)
    froze the content on that frame.
- **Launch speed:** AppKit's own estimate of the finger velocity, taken from the finger events
  it saw. Read from the code: an exponential average of delta / dt per axis, first read as
  giving the newest sample weight 0.8 (0.2 to the old value). Samples less than 2 ms apart are
  skipped. It resets after a gap of more than 0.2 s, and it is clamped to ±20000 pt/s. In the
  VM, recomputing that average from our posting times gave 0.6 to 1.0 times the fitted launch
  (median about 0.87), but the timestamps AppKit uses could not be observed there.
- **Launch, measured under a real trackpad (2026-12-17):** the AppKit reference's recordings of
  the owner scrolling a native list hold every finger event with its own timestamp and the drawn
  offset every frame. On the 22 flicks whose glide the list drew, the fitted launch is 0.51 of
  the 0.8-weighted average (p10 0.42, p90 0.55) and 1.00 of the average with the newest weighted
  0.2 (p10 0.99, p90 1.04, min 0.96, max 1.16). So the weights were read the wrong way round,
  or the system's events feed the average otherwise; either way, the 0.2 weighting predicts
  the native launch within a few percent (kit/docs/scrolling.md, "As a native Mac list").
  The scripted VM flicks do not agree (they launched faster than even the 0.8 average); they
  are not a trackpad's events.
- **For the implementer:** on lift, take the average of the finger velocity, the newest sample
  weighted 0.2. Run
  v0 (1 - t/T)^3 with T = 0.063 v0^(1/3). Stop at T, or at once if the system's glide ends
  first. A new touch stops it.

## 2. Past an end (rubber band)

### 2.1 Stretch under the fingers

    stretch(x) = H x (1 - 1 / (1 + c x / H)),  c = 0.075 (trackpad)

- x is how far the fingers have pulled past the end, in pt (the sum of the deltas beyond the
  end).
- H is the visible length of the view on that axis.
- The drawn stretch is floored to a whole point.

Small pulls give about x / 13.3. The stretch can never exceed H.

- **Constants read:** the trackpad coefficient is 0.075. A separate coefficient for direct touch
  is 0.55, and it does not apply to the trackpad. With no size (H <= 0), the stretch is x / 20,
  where 20 is AppKit's rubber-band stiffness.
- **Verified live:** staircase pulls of 70 pt at a time, held, up to 1400 pt, at view heights of
  300, 600 and 900 pt: 59 held values with 0 mismatches against the floored formula. Examples at
  600 pt: pull 240 gives 17, 480 gives 33, 1400 gives 89. At 300 pt the same 1400 gives 77, at
  900 pt 94. A fit over c and a scale of H prefers exactly c = 0.075 and exactly H.
- **Speed does not matter:** the same 480 pt pulled as 4 x 120, 12 x 40 or 24 x 20 per event all
  reach 33.

### 2.2 Return after release

    s(t) = (s0 + 0.31 u t) e^(-t / 0.08 s)

- s0 is the stretch at release, and u its outward speed at release (pt/s, clamped to ±20000).
- This is a critically damped spring with a time constant of 0.08 s.
- From rest (u = 0): s(t) = s0 e^(-12.5 t).
- **Verified:** read from AppKit's own function and called in-process. Live returns from 17 and
  33 pt matched the formula within a frame (33 gives 28, 23, 18, 15, 12, 10, 8, 7, 6, 5, 4, 3,
  2, 1, 0 over about 0.33 s; 48 gives 40, 33, 27, 22, 18, 14, ...).
- **After fingers lift past the end while still pulling (T331):** on a native list under real
  fingers (the AppKit reference's recordings of 2026-12-16 and 17), the speed term is 0.88 of
  `0.31 u` for u the 0.2-weighted average of the finger's speed that launches a glide (1.2): 37
  lifts past the top at 1,100 to 20,000 pt/s, whole returns within a median 1.2 pt with
  `0.273 u`, against 6.1 with `0.31 u`; the same factor at every speed and at the 20,000 pt/s
  cap. Whether AppKit scales the speed or measures it otherwise there was not found in the code;
  a glide that reaches an end keeps 0.31 (2.3).
- **At rest:** the drawn offset rounds to whole points, so the return is visible until the
  stretch is under 1 pt. With u = 0 that is ln(s0) / 12.5 s (0.23 s from 17 pt, 0.28 s from
  33 pt), plus a frame. The exact internal threshold was not established.

### 2.3 A glide that reaches an end

- AppKit's own glide (1.2) reaching an end turns into a stretch. Earlier outside measurement:
  at about 1000 pt/s the stretch peaks at 8 pt, which fits s(t) = 0.31 u t e^(-t / 0.08 s)
  with u the glide's speed at the end (the same spring, starting at the end with zero stretch).
  The spring's peak is 0.31 u x 0.08 / e = 0.00912 u. That is 9.1 pt at 1000 pt/s, 8 pt after
  flooring and with the glide slower when it arrives. The impact speed is clamped at
  20000 pt/s, so the stretch never exceeds about 182 pt.
- AppKit's calculator has its own rubber-band velocity at the end. It was not checked live
  separately; confidence medium.

## 3. Scroll bar (overlay style)

AppKit's own `NSScroller` was measured black-box, its knob and track rectangles read for 6 track
lengths and 7 knob proportions.

- **Scroller width:** 15 pt at the regular and small sizes, 17 pt at the mini size.
- **Knob:** 6 pt wide, its outer edge 3 pt in from the scroller's outer edge (x = 6 to 12 in a
  15 pt scroller).
- **Track (slot):** the scroller's length less 3 pt at each end.
- **Knob length:** max(26, floor(p x (L - 6))), where p is the visible share
  (visible / content) and L the scroller's length. The minimum of 26 pt holds at every length
  from 60 to 1000 pt. Checked in 42 cases: for example, at L = 600, p = 0.1 gives 59; at
  L = 1000, p = 0.03 gives 29.
- **Knob position:** from the track's start at 0 to the track's end at 1, i.e. the knob's start
  is 3 + value x (L - 6 - knob).
- **Past an end:** the knob uses p = (visible - stretch) / content in the same formula. Live, at
  a 600 pt view, it goes 41 to 40 to 39 at stretches of about 13 and 28.
- **Widened on hover:** 11 pt wide, over an 11 pt track. This is the outside measurement; the
  code was not read for it.
- **Corner clearance:** not read from the code. The outside measurement stands: a list reaching
  the window's rounded bottom corner keeps the knob 10.5 pt clear.
- **Timing:** the delays and fades were not found in code within this task; the outside
  measurements in `scrolling.md` stand.

## 4. Mouse wheel

Not established in this task; see "Not found". What is known: on macOS every wheel event
already carries the system's accelerated line count, and AppKit moves 10 pt per line at once,
without smoothing. This is the outside measurement in `scrolling.md`, confirmed there frame by
frame.

## Not found

- **The exact launch factor of AppKit's own glide** could not be observed in the VM (scroll
  events are handled off the main thread, the view never sees most finger events, and synthetic
  posting has 2 to 14 ms of timing jitter). It was fitted afterwards on a real trackpad (1.2,
  "Launch, measured under a real trackpad").
- **Stop speed of the glide events in points.** It lives in raw units (0.5 per frame), and the
  raw-to-point gain changes during a glide. The recording's natural ends fall between 0.65 and
  1.7 pt/frame.
- **The glide events' start threshold in points** (5 raw units per trackpad frame).
- **The startup table S_n** is empirical. It depends on the device's acceleration table and the
  user's scroll-speed setting.
- **Scroll bar fade delays and durations** were not found in the code within this task.
- **Mouse wheel acceleration.** The open-source IOHIDFamily (APSL) has the system's
  scroll-acceleration code: `IOHIDEventSystemPlugIns/IOHIDAcceleration.cpp` and
  `IOHIDPointerScrollFilter.cpp`, in Apple's `apple-oss-distributions/IOHIDFamily`. It is the
  place to start: a speed-dependent curve over a short history of events. Its constants were
  not checked against behavior here, because the VM has no physical wheel. Needed: a real mouse
  on a Mac, recording `scrollingDeltaY` against notch timing.
- **The internal "at rest" thresholds** of the return. The drawn behavior is fully described by
  the formula and whole-point rounding.

## Differences from what we had measured

Against `kit/docs/scrolling.md` as it stood when this was written. The column "Ours so far" is
the first fit to classic macOS, which was removed on 2026-12-17 when the owner chose the native
list's physics (D62 as refined; scrolling.md, "History"): its rows (glide model, glide length,
stretch, return, carry) compare against physics that no longer exists, and are kept as the
record of what changed. What we draw now is this document's column, as `docs/backend.md`
("Scrolling physics") states it. The scroll bar's rows still hold.

| Item | Ours so far (the removed first fit, for the physics rows) | This document |
|---|---|---|
| Glide model | one exponential, deceleration 4.0/s (tau 0.25 to 0.30 s), launch 1.55 x the last delta | the native list draws its own cubic ease-out, T = 0.063 v0^(1/3); the system's glide events decay by speed (r(v), 2.25/s fast to 5.16/s slow), launch 1.44 x the filtered finger speed |
| Glide length | follows the momentum events (up to 2 s) | a native list stops at T (0.6 to 1.1 s typically), however long the events run: matches the measured "AppKit's glide stops a second sooner" |
| Stretch under the fingers | linear, about 1/14 of the pull (17 at 240) | H (1 - 1/(1 + 0.075 x / H)), floored; 17 at 240 for H = 600, but it bends: 89 at 1400, not 100; smaller views stretch less |
| Return | about 0.29 to 0.32 s | spring s0 e^(-t / 0.08 s) (with a velocity term 0.31 u t); visible for ln(s0) / 12.5 s |
| Carry of a glide into the stretch | 0.27 (WebKit 0.31) | 0.31, the same spring constant, with impact speed clamped to 20000 pt/s |
| Minimum knob | 26 | 26, confirmed |
| Knob and track | 6 pt at 3 from the edge, track inset 3 | the same, confirmed; scroller 15 pt wide |
| Knob length | floor(track x visible / content) | max(26, floor(p x (L - 6))), the same rule |
| Fades and timings | 0.55 s, 0.22 s, 0.70 s, 0.80 s | not changed: not found in code |
| Wheel | 10 pt a line, no smoothing | not changed |

## Tools

The measuring programs used are ours: gesture generators and analyzers, and probes that call
AppKit's public classes and run its calculators black-box. They were kept in the VM. The bench
app `akref` is in `kit/tests/bench/appkit/`; `gplay` was deleted in T123 and is in the history
before that commit.
