# Scrolling: ours against AppKit

Every scrolling element scrolls the same way on every platform: our own scrolling, with the
glide, the stretch under the fingers and the return of a native Mac list (the owner's choice in
the canvas, T020; D62 as refined on 2026-12-17). Its model and values are in "As a native Mac
list" below. This page says how close it is to AppKit's `NSScrollView`, gesture by gesture, how
that is measured, and what is not measured yet.

## Recording and comparing

A native list to feel beside ours, on a Mac: `kit/apps/canvas/dev/open-appkit-ref` opens a plain
AppKit `NSScrollView` (overlay scroller, 60 rows of 28 points) in a small floating window, the
size of the long list of "Scrolling / Glide and stretch" when that entry is open, and records
every scroll event (with its own timestamp) and every drawn frame's offset to
`build/scroll/appkit-ref-*.jsonl` (`--stop` closes it).
`python3 kit/tests/bench/scroll_native_flicks.py --launch FILE...` fits the native list's glide
to each flick it drew and sets its launch against the finger's average speed;
`scroll_native_flicks.py NAME FILE... > tests/data/scroll/NAME.json` makes a replay fixture of
those flicks (numbers only).

On a Mac, under real fingers (the owner's recordings):

1. `KIT_SCROLL_RECORD=build/scroll/rec.jsonl kit/apps/canvas/dev/open-mac`, open "Glide and stretch", keep the window visible, scroll each list.
2. `python3 kit/tests/bench/scroll_analyze.py build/scroll/rec.jsonl` per gesture: latency, glide, stretch, return, frames presented against due at the display's rate.
3. Add `--replay target/release/examples/scroll_trace` to run the same finger events through our physics headless.

The recorder's lines are described in `crates/backend-rune/src/scroll_record.rs`. A window
covered whole draws nothing, so records nothing; its `vis` lines say when.

## The AppKit reference

`tests/bench/appkit/` holds the tools, run in the macOS test virtual machine:

- `akref.swift`: a plain `NSScrollView` with the overlay scroller, recording every scroll event
  it receives and, at every display-link frame where something changed, its offset and scroller.

`tests/bench/scroll_fixture.py` turns an `akref` recording into a fixture in `tests/data/scroll/`:
the events AppKit received and the offsets it drew. The `scroll-replay` conformance check feeds
each fixture's events to our physics headless (`crates/backend-rune/examples/scroll_trace.rs`)
and compares frame by frame.

What the check allows for, all measured in the virtual machine:

- AppKit draws in whole points at scale 1, an offset rounded towards zero, so ours must round to
  what it drew within half a point.
- AppKit draws about 20 ms behind its events (a drag: median 20 ms, 17 to 32 ms), so ours is
  aligned within a frame of that lag before comparing.
- Posted point deltas are whole points, so the gestures are written in whole points.

Under today's default (a native Mac list's physics), on the Linux build machine:

| Fixture | Resting place, ours / AppKit | Deepest stretch, ours / AppKit | Worst frame after lift, ours / AppKit |
|---|---|---|---|
| slow-drag | 300 / 300 | none | none (no glide) |
| fast-drag | 600 / 600 | none | none |
| tiny (sub-point and start-threshold moves) | 208 / 208 | none | none |
| drag-past-top (240 pt pull, held, released) | 0 / 0 | -17.48 / -17 | -15.3 / -15 |
| regrab-bounce (pull, release, grab again during the return) | 0 / 0 | -8.87 / -9 | **-6.12 / -7: a known difference** (`KNOWN`, T098), 0.38 pt beyond the half point, the first frame after the second release (below) |
| wheel-5 (five mouse-wheel notches, no smooth scrolling) | 250 / 250 | none | every frame within half a point (10 pt a notch, at once; the renderer's default, 40 pt eased over 200 ms, reached 383) |
| glide-into-top (a glide reaching the top at AppKit's speed there, 924 pt/s) | 0 / 0 | -8.56 / -8 | -3.38 / -2 (the first frame past the top), every frame from the crossing within half a point |
| glide-to-top (ours started where its glide comes to rest at the top) | 0 (expected 0) | none (expected none) | |
| native-flicks (22 real flicks on a native list, below; the default launch) | | | our glide's path within a median 0.48% of the native list's (rms), one flick over 5% (8.6%) |

**regrab-bounce.** AppKit's stretch grows after each lift in this fixture: 8 whole points held,
9 on the first frame after the lift (0.11 s after the last finger movement); 6 held, 7 after
the second (0.22 s after it). Ours starts its return at once: the renderer takes the speed at a
lift to be zero after 0.1 s without movement, and the native return's speed term
(`0.31 u t`) is then zero. The first release passes on the tolerance, the second does not, and
because AppKit's stretch at the regrab is deeper than ours by the first kick, the second pull is
deeper too. What AppKit uses for `u` after a pause (the stretch's own speed, by its size, and
not reset by the pause) is not established: the fixture's offsets are whole points and only two
releases show it. Matching it is a renderer change (the speed a return starts with after a
pause), not made on two data points; the classic physics passed this fixture with a deeper
stretch. The fixture is marked as a known difference (its `known` field: the check prints
`KNOWN`, neither a pass nor a failure, and `FIXED` once it passes) until T098 has measured a
native list's lift after a pause under a real trackpad.

glide-into-top was recorded in the virtual machine with scripted events, whose launch is not a
real trackpad's (below): ours is started where its own glide reaches the top at the speed
AppKit's did there (carried from its last three frames to the crossing: 924 pt/s), and the
frames are compared from each side's crossing. The fixture held the platform's glide with our
edges until 2026-12-17.

The wheel row holds on macOS only. There each scroll event carries the system's line count
(`scrollingDeltaY`), already scaled by its wheel acceleration, and AppKit scrolls 10 points a
line at once; our own scrolling does the same there. Elsewhere a notch arrives as one line with
no acceleration, so 10 points would crawl: the renderer's own wheel stays (120 points a line on
Linux, eased) until the wheel is designed with our compositor. The fixture's notches were posted
as one line each, 60 ms apart; what a real mouse delivers (fractional and accelerated line
counts) is not measured yet.

A diagonal gesture (more horizontal than vertical) over a vertical-only list moves nothing, as
AppKit's: the AppKit preset's cross-axis rule. It is checked by `pan.list-diagonal` ("Both ways",
below).

## Acceptance run: whole gestures, live

Measured on 2026-12-16 with the first default, the classic physics (list A of the comparison;
retired, below). The drags, edges, wheel and axes are the same under today's default; the glides
are not ("As a native Mac list").

The same gestures posted through the system to AppKit's `NSScrollView` and to our window
(`tests/bench/scrollref`, 300 rows of 28 pt, the renderer with the diagonal change), in the
macOS test virtual machine at 60 Hz, scale 1. "Ours" uses our physics and drops the system's
momentum; "platform" follows the system's momentum (the renderer's own default on macOS).
Frame by frame, a live run differs more than a replay: the system coalesces events differently
for each window, so the per-frame columns below take out AppKit's drawing lag (the best shift
of 0 to 50 ms) and round ours to whole points as AppKit draws. Latency is from an event's
system timestamp to the first frame drawn after it (AppKit: the frame whose display-link time
follows it). The reference app and the gesture tools (`tests/bench/scrollref`,
`tests/bench/appkit/gplay.swift` and `gestures.py`) were deleted in T123 once the comparison
was done; they are in the history before that commit.

| Gesture | Momentum | Resting place, ours / AppKit | Worst frame, ours minus AppKit | Glide after lift, ours / AppKit | Stretch, ours / AppKit | Latency, ours / AppKit | Frames drawn / due while moving |
|---|---|---|---|---|---|---|---|
| slow drag | none | 300 / 300 | -2.7 pt | none | none | 19 / 18 ms | 118 / 120 |
| fast drag | none | 600 / 600 | -24.9 pt (coalescing) | none | none | 3 / 23 ms | 25 / 26 |
| tiny moves | none | 208 / 208 | -1.2 pt | none | none | 4 / 34 ms | 6 / 6 |
| drag past top, release | ours | 0 / 0 | 5.0 pt during the return | 16 / 15 pt, 0.46 / 0.32 s | -17.8 / -17 | 17 / 89 ms | 88 / 105 (held still for 0.3 s) |
| release during bounce-back, grab again | ours | 0 / 0 | -1.9 pt | 5.5 / 5.1 pt | -9.2 / -8 | 4 / 93 ms | 77 / 95 (held) |
| flick and glide | ours | 704 / 1117 | -438 pt | 536 pt in 1.92 s / 1013 pt in 0.85 s | none | 7 / 32 ms | 121 / 121 |
| flick and glide | system's | 813 / 1117 | -379 pt | 651 pt in 1.38 s / 1013 pt in 0.85 s | none | 15 / 32 ms | 87 / 88 |
| fast flick | ours | 851 / 1404 | -577 pt | 728 pt in 2.02 s / 1354 pt in 0.98 s | none | 1 / 27 ms | 125 / 124 |
| flick into the top | ours | 532 / 0 | 623 pt | 731 / 1334 pt | 0 / -8 | 5 / 20 ms | 127 / 127 |
| second flick during a glide | ours | 1272 / 1947 | -698 pt | 564 / 1027 pt | none | 3 / 30 ms | 147 / 146 |
| touch that stops a glide | ours | 559 / 969 | -379 pt | stopped / stopped | none | 11 / 23 ms | 23 / 23 |
| diagonal over a vertical list | none | 200 / 200 (neither moves) | 0 | none | none | | |
| horizontal list | none | 400 / 400 | 9.1 pt | none | none | 1 / 22 ms | 32 / 31 |
| nested: inner horizontal list, horizontal drag | none | 200 / 200 | 6.5 pt | none | none | 9 / 33 ms | 21 / 21 |
| nested: vertical drag over the inner list | none | 300 / 0 | 272 pt | none | none | 15 ms / no movement | 30 / 30 |
| nested: diagonal over the inner list | none | 0 / 0 (neither moves) | 0 | none | none | | |
| wheel, one notch | none | 210 / 210 | within a point (AppKit's frame comes later) | none | none | 5 / 25 ms | 1 |
| wheel, five notches | none | 250 / 250 | 6.9 pt (timing of a notch) | none | none | 5 / 32 ms | 5 |

What the table says:

- **Drags, edges, wheel, tiny moves, axes:** the same resting places, the same stretch within a
  point, and per-frame differences that come from when each window received its events; fed
  the very events AppKit received, ours is within half a point of every frame (the replay
  table above). Ours draws an event 1 to 19 ms after it happened; AppKit 18 to 34 ms on drags
  and about 90 ms at the start of a pull past an edge. Our glides drew every frame due (the platform mode missed 6 of 113 in one);
  the counts short of due elsewhere are the 0.3 s holds where nothing moves.
- **Glides do not match, and this run cannot say by how much.** Momentum here is scripted
  (`gestures.py`: an exponential decay at 60 Hz). Given it, AppKit glides about 1.5 times as
  far as the momentum it was sent, in under a second; the platform mode follows the momentum
  it was sent exactly; ours ignores it and glides about half AppKit's distance over twice the
  time: a long, slow tail (an exponential decay at 4.0 per second). A real
  trackpad's momentum is the reference, so the owner's recordings decide the fit.
- **Nested, vertical over a horizontal inner list:** AppKit's inner view takes the vertical
  gesture and nothing moves; ours passes it to the outer list, which scrolls. We keep ours, a
  deliberate difference until the owner decides (D63 follows AppKit's behaviour elsewhere).
- **Diagonal:** fixed by the renderer change; both stay still.
- **Overlay scroll bar:** this run had none in ours; every scrolling element now draws one,
  built to AppKit's numbers (below).

## As a native Mac list

The default, for every scrolling element on every platform (core `ScrollPhysics::MacList`, the
renderer's preset `ScrollPhysics::APPKIT_NATIVE` with the launch below). It is our own
scrolling: the system's momentum events are dropped, and the glide is computed from the finger
deltas, with the physics an `NSScrollView` draws by itself, from kit/docs/macos-scrolling-values.md.
`KIT_SCROLL_PHYSICS=renderer` gives the renderer's own, looser physics for comparison.

- **Glide:** a cubic ease-out, `v(t) = v0 (1 - t/T)^3` with `T = 0.063 v0^(1/3)` seconds,
  covering `v0 T / 4`: 0.63 s and 158 pt at 1000 pt/s, 0.91 s and 682 pt at 3000. A step needs
  only the current speed (the cube root of the speed falls by 1/0.063 per second), so it is
  exact at any frame rate, and a snap point's projection uses the same curve.
- **Launch:** an exponential average of the finger's speed over its movements, each movement's
  distance over the time since the one before; movements under 2 ms apart are counted with the
  next, a pause over 0.2 s starts over; at most 20,000 pt/s. The newest movement is weighted
  0.2, the launch fitted on a native list (below): the owner's choice (T080, 2026-12-18: "the
  same distance as a Mac list"). The launch the owner first felt when choosing list D in the
  canvas, the newest weighted 0.8 (the renderer's preset, as the system's code was first read),
  carries the same flick about 2.5 times as far; it stays a switch away in the "Glide and
  stretch" entry, for the whole window (`{"op":"launch","launch":"native"|"chosen"}`; core
  `GlideLaunch`, default `Native`; the backend's `with_launch`, `platform.rs`).
- **When a lift glides:** only when the fingers still move as they lift. A lift whose last
  movement (its distance over the time since the movement before, those under 2 ms apart counted
  together) is slower than 100 pt/s starts no glide, however fast the stroke was before: macOS
  starts no momentum then, and a native list glides only on that momentum (below, "When a lift
  glides"; the renderer's `ScrollPhysics::min_lift_speed`, set by the native list's preset).
- **Stretch under the fingers:** `c x / (1 + c x / H)` with c 0.075 and H the list's own visible
  length on that axis, so a short list stretches less (600 pt: 17 for 240 pt of pull, 33 for
  480, 89 for 1400; 300 pt: 77; 900 pt: 94 for 1400). AppKit floors what it draws to whole
  points; we do not, the drawn offset is ours to snap.
- **Return:** `(s0 + 0.31 u t) e^(-12.5 t)`, as AppKit's; from a still hold, `s0 e^(-12.5 t)`. A
  glide that reaches an end starts that return from the edge with its speed there: deepest
  `0.31 u / (12.5 e) = 0.00912 u`. Fingers that lift past an end while still pulling carry 0.273
  of their speed, not 0.31: `(s0 + 0.273 u t) e^(-12.5 t)`, a native list's ("A lift past an
  end", T331; the renderer's `ScrollPhysics::lift_carry`, set in its native list's preset). The
  earlier 0.31 had a switch in the "Glide and stretch" entry until the owner chose the native one
  (2026-12-22: "The native setting feels right: remove the switch").
- **Mouse wheel on macOS:** AppKit's line, 10 points, at once (the system has already
  accelerated the line count). Elsewhere the renderer's own wheel (120 points a line on Linux,
  eased) until the wheel is designed with our compositor.

**The launch, against a native list under a real trackpad.** The AppKit reference's recordings
of the owner's hands on a native list (four sessions, 2026-12-16 and 17) hold every finger event
with its own timestamp and the offset the list drew every frame. For each flick whose glide the
list drew (22; cut where the list reaches an end, the next touch, or the end of the system's
momentum, which stops a native list at once), the cubic was fitted to the drawn offsets: every
one fits within 0.13 to 0.68 pt rms (one 1.48), so the shape is confirmed, and its launch is
well determined. Against the average of the same finger events:

| Newest movement weighted | Native launch / average: median | p10 to p90 | min, max | sd of the log |
|---|---|---|---|---|
| 0.8 (the first reading; the launch first felt, now the switch's other side) | 0.51 | 0.42 to 0.55 | 0.34, 0.80 | 0.18 |
| 0.5 | 0.62 | 0.53 to 0.69 | 0.50, 0.88 | 0.13 |
| 0.3 | 0.80 | 0.74 to 0.87 | 0.73, 0.95 | 0.07 |
| **0.2 (the fitted launch, the default)** | **1.00** | **0.99 to 1.04** | **0.96, 1.16** | **0.037** |
| 0.1 | 1.43 | 1.23 to 1.64 | 1.03, 1.73 | 0.14 |

With 0.8, list D launched about twice as fast as the native list and glided about 2.5 times as
far: that is what the owner first felt and chose list D with. Given both side by side in the
canvas, they chose the fitted launch (T080). A control: the same fit on our list D's own glides
in the owner's canvas recordings of the same days gives 1.0 to 1.1 of the 0.8 average, as it
was built, so the fit reads a launch correctly from such recordings. Replayed through our
physics with the fitted launch, our glide follows the native list's drawn path within a median
0.48% of its length (rms; 36% with 0.8). The confidence is now medium-high: 22 flicks of one person on one trackpad, at
2000 to 19,000 pt/s of finger speed.

One measurement disagrees: in the virtual machine, AppKit launched scripted flicks (a ramp of
posted events) faster than even the 0.8 average (0.6 to 1.0 of its launch); with 0.2 our glide
from glide-into-top's scripted events is about a third of AppKit's there. The scripted events
are not a trackpad's (their timing jitters by 2 to 14 ms, and the view does not see most of
them), and the average depends on exactly those timings and on which events arrive; the real
trackpad, under real hands, is what a native list will meet, so it is taken as the reference.

Where a glide ends: measured again on 60 flicks of the owner's on a native list (T220), a native
list's own curve ends by itself at about 8 to 15 pt/s, 84 to 333 ms before the system's momentum
events end; ours runs on to 1 pt/s, about 70 ms and 0.3 pt longer, which no hand feels. (This
page said before that the momentum's end stops a native list at 0.6 to 0.9 of T: that is what
fingers touching the trackpad during the glide do, "A plain list against AppKit" below.)

### When a lift glides

The owner, 2026-12-21, on the canvas's sidebar: "Still feels a little bit off compared to basic
macOS." The difference a hand feels most (T220): a stroke that slows to a stop under the fingers
before they lift. macOS sends no momentum after it, so a native list stays where the fingers left
it; ours launched a glide from the average of the stroke's movements, which still carries its
fast part (a 690 pt stroke ending in movements of 4, 3, 1, 0 and 1 pt launched at 1,059 pt/s and
glided 170 pt). On 735 of the owner's real lifts (the canvas's recordings of 2026-12-16 to 21,
the sidebar's of 2026-12-21 among them), macOS sent momentum after 550:

| Rule for a glide | Agrees with macOS | Glides where macOS sent no momentum | No glide where it sent some |
|---|---|---|---|
| Before: the average over 40 pt/s, the last movement under 0.1 s old | 81% | 130 (median 24 pt of drift, up to 204) | 9 |
| **Now: and the last movement at least 100 pt/s** | **94%** | **9** (median 9 pt, one over 20) | 38 (all but three would have glided under 20 pt) |
| ... at least 80 pt/s | 94% | 11 | 35 |
| ... at least 150 pt/s | 92% | 3 | 55 (ten over 20 pt) |

On the sidebar's own gestures (the two recordings since the owner's remark, 103 lifts): 71%
before (30 drifts, median 34 pt, up to 170), 93% with the rule (no drift left; 8 glides missed,
all under 20 pt).

The last movement alone decides as well as any average of the last few tried (the newest
weighted 0.5 or 0.8, the last two movements); the launch, when there is a glide, is the fitted
one, unchanged. macOS's momentum starts 6 ms after the lift (median; 17 ms at p90), so it is
decided at the lift, from the fingers' last movements, as this rule decides it. Linux sends no
momentum, so the rule is ours on every platform, one named value that moves with the rest of the
trackpad's feel when our compositor takes it (D200).

The checks `scroll.lift.stays` and `scroll.lift.glides` (in the `mac-list` group,
`tests/lib/scroll_lift.py`) replay 80 of those lifts (`tests/data/scroll-lifts/lifts.json`, made
by `tests/bench/scroll_lift_fixture.py`, numbers only): 40 after which macOS sent no momentum but
the launch alone glides, of which at least 80% must stay within 2 pt of where the fingers left
the list (2 of 40 did before, 35 with the rule), and 40 after which it sent momentum and the
launch glides at least 20 pt, of which at least 90% must glide (39). The rule is in the renderer
since pin-2026-12-21d (patches/rune/README.md, "Scrolling: one path for every view").

### A lift past an end

The owner, 2026-12-21: "I think out bounce scrolling, when at an edge, still allows us to go way
farther than macOS." (T331.) Their canvas's recording of that morning holds four arrivals at an
edge, all at the top of the canvas's sidebar (995 points tall, fitted from its held pulls within
0.03 points): a glide into the top at about 2,000 pt/s (18.5 points deep; a native list gives
`0.009 u`, 18), a slow pull (4.4), and, just before the remark, ten fast flicks at the top, each
begun while the last one was still springing back and lifted past the edge at 6,000 to 20,000
pt/s. Those went 62 to 278 points deep: most of it after the lift, from the return's speed term.

A native list does the same with such flicks, a little less deep. The AppKit reference's
recordings of the owner's fingers (2026-12-16 and 17, a list 480 points tall, its height read
from its knob on 1,192 frames; one session 593) hold 37 lifts past its top of the same kind, 24
of them begun during a return, the deepest 244 points. Replayed through our physics:

| | Ours with 0.31 (before) | Ours with 0.273 (now) |
|---|---|---|
| Deepest stretch after the lift, ours over native: median (p10, p90) | 1.09 (1.06, 1.14), deeper on 36 of 37 | 1.00 (0.95, 1.02) |
| Whole runs, every drawn frame (rms, median of the lifts) | 6.1 points | 1.2 points |
| Under the fingers, before the lift (median, ours minus native) | +0.4 points (the stretch and the catch of a return match) | the same |

The stretch under the fingers and the catch of a return were already the native list's; only
the speed carried into the return after a lift differed. One factor on that speed term, fitted
over the whole returns, gives 0.88 of 0.31: 0.273. The factor is the same at every speed (1,100
to 20,000 pt/s, 0.82 to 0.92 for single lifts) and capped lifts show it as well, so it is a
carry, not a lower speed limit. A glide that reaches an end keeps 0.31 (`0.009 u` against
`0.00912 u`, T220, "A plain list against AppKit"), so the two are separate values in the
renderer (`rebound_carry` for a glide, `lift_carry` for a lift).

The owner's ten flicks on the sidebar, the deepest stretch after each lift, ours as recorded
against the native list's for the same input. The native column is the model carried to the
sidebar's height, not a recording: the stretch under the fingers by the view's length is read
from the system's code and checked at 300, 600 and 900 points; the return has no length in it
(AppKit's own function, called in-process); the 0.88 is fitted at 480 and 593 points only.

| Flick | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 |
|---|---|---|---|---|---|---|---|---|---|---|
| Ours before (recorded) | 62 | 94 | 112 | 107 | 140 | 142 | 251 | 148 | 273 | 278 |
| Native (model) | 55 | 84 | 102 | 95 | 125 | 130 | 231 | 135 | 257 | 260 |
| Ratio | 1.12 | 1.12 | 1.11 | 1.12 | 1.12 | 1.09 | 1.09 | 1.10 | 1.07 | 1.07 |

So the stretch after a flick at an end was 7 to 12% deeper than a native list's. The depth
itself, up to about 250 points, is a native list's too: the speed term of a return from a lift
at the speed limit is `0.273 x 20,000 = 5,460` pt/s.

The check `scroll.edge.lifts` (in the `mac-list` group, `tests/lib/scroll_edge.py`) replays 34 of
those native lifts in 10 runs (`tests/data/scroll-edge/native-lifts.json`, made by
`tests/bench/scroll_edge_lifts.py`, numbers only) through `scroll_trace` over a list as tall as
the native one: the deepest stretch after each lift must be within 4% of the native list's at
the median and 10% for every lift, and every run within 2 points rms of what it drew.
A second check held the switch's other side (still at least 5% deeper at the median); it went
with the switch.

Not measured:

- **A native list as tall as the sidebar.** The AppKit reference takes any size:
  `build/kit-mac/akref build/scroll/appkit-ref-tall-$(date +%Y%m%d-%H%M%S).jsonl --rows 300 --w 260
  --h 995 --x 60 --y 40 --seconds 3600 --font 12 --title "AppKit list" --beside` (after
  `kit/apps/canvas/dev/open-appkit-ref` has built it), then `tests/bench/scroll_edge_lifts.py
  FILE:995` reads the lifts.
- **A view whose content fits** (sidebars and the Tasks app's list bounce, T267). A native list
  whose content fits stretches under a held pull about as at a long list's end (12 points down
  and 15 up for 150 points in a 600-point view, scripted events in the macOS test VM; the
  formula gives 11; "Bounce when the content fits"). A flick there, and any real trackpad, are
  not measured; ours treats it as any end.

### Fingers that rest (Linux)

On our desktop, two fingers put down on the touchpad during a glide stop it where it is (T449,
owner, on the laptop: "when stopping the scroll by bringing my fingers down on the trackpad after
a flick, it should stop instantly"). The path, with nothing in an app's code:

- The input library reports fingers down and still as a hold gesture, 40 to 45 ms after they
  land (measured on an emulated touchpad of the laptop's size, with tap to click on and off, and
  right after a flick). Our compositor forwards it as the pointer-gestures protocol's hold, with
  its finger count, to the surface under the pointer only (`desktop/compositor`, README).
- The renderer's Wayland seat takes a two-finger hold as the start of a touchpad scroll that has
  not moved yet: the same event macOS's may-begin phase becomes. So both platforms reach one
  place, the trackpad's catch, which holds a glide where it is. The hold's end, when the fingers
  lift or start another gesture, is that scroll cancelled. If the fingers start to scroll, the
  scroll's own events go on from the caught place, as on macOS. The seat's change is a patch on
  the fork (`kit/patches/rune/`, `wayland-hold-stops-glide.patch`).
- One finger is not a scroll and stops nothing: the input library also reports a one-finger hold,
  as when the pointer is about to move. Three or more fingers stop nothing either; on our desktop
  they are not scrolling. A hold while nothing glides changes nothing visible.
- Under a compositor without the protocol's hold (version 3), nothing changes. sway offers it, but
  its headless backend in our checks has no input device to make one.

**Past an end.** Fingers put down while a list springs back from past an end hold the stretch
where it is, and the return goes on from there when they lift or move. That is what a macOS
may-begin does in our scrolling too. It differs from a native Mac list, which, by the paragraph
on the catch below, stops a glide at the touch but leaves a return past an end alone. Matching it
would be a rule of the catch itself, in the trackpad's state machine, for both platforms at once:
a touch that catches a return lets it go on. It is not built; the owner's to ask for.

**Checks.** `--only hold` (packages/components/test/hold.py), under our compositor only: a pull
past the top held while two fingers rest and home after the lift; a flick stopped by two fingers,
its travel after the hold at most two frames at the speed it had, still while they rest and after
they lift; the same flick going on as far as without a hold under one finger. The compositor's own
check (`scrolling`) has the hold reaching the surface under the pointer and nothing else.

### A plain list against AppKit, under the owner's fingers

The review of 2026-12-21 (T220), phase by phase, ours against a native list on the owner's own
gestures: the native reference's recordings (60 flicks on an `NSScrollView`) and our canvas's
(2,853 lifts, our drawn offsets where a list was recorded: the long list and the stage). The
canvas's sidebar was not among the recorded lists then (its list, `canvas-list`, is in
`KIT_SCROLL_RECORD_KEYS`'s default since), so its gestures were read and its frames were not. Ranked by
how much a hand feels it:

| | Ours | AppKit | |
|---|---|---|---|
| 1. A stroke that slows to a stop under the fingers | glided on: 190 of 868 lifts, median 27 pt, up to 204 | stays | fixed, "When a lift glides" |
| 2. Fingers that touch during a glide | it goes on until their next event (began or may-begin), 41 to 110 ms later, median about 60: a median 3 pt further, up to 40 (12 catches in our drawn frames; about 35 pt at 650 pt/s) | stops on the system's momentum-end event, which macOS sends at the touch | not fixed on macOS: "Follow-up"; on Linux the glide stops at the input library's hold (T449, "Fingers that rest") |
| 3. Delay from an event to the screen (the sidebar's recording) | median 43.3 ms, p90 57; 18% of frames reach the screen two or more refreshes after the one aimed at | median 43.6 ms to its display link's frame | not fixed: the presenter's pacing, not scrolling; the stage's recordings are at 59 to 62 ms |
| 4. A vertical stroke whose first movement is horizontal | the whole stroke scrolls nothing over a vertical list (the axis is picked from the first movement, and the cross axis is inert): 7 of 2,447 vertical strokes | not measured | reported |

The same within what can be measured: tracking (1:1 on both; AppKit draws one event behind), a
clean flick's launch (ratio 1.00, also for a flick during a glide: neither adds the glide's speed
to the new flick), the glide's natural end (above), the stretch while pulled (96% of 27 frames
within 1 pt of the curve), the return after a lift (38 returns: AppKit's speed term within 0.96
to 1.06 of ours, saturating at 6,250 pt/s, which is 0.31 times 20,160; ours caps the launch at
20,000; T331 found otherwise on 37 lifts past the top of the same recordings, 0.88 of ours,
fitted over whole returns: "A lift past an end"), a glide into an end (deepest `0.009 u` at 76 ms; ours `0.00912 u` at 80 ms), slow drags
(no points lost on either side: the first event's delta counts on both, all deltas are whole
points) and frame pacing while scrolling (about 5% of refreshes doubled on both). Not measured:
the sidebar's own frames, the scroll bar's fade under real fingers, and what AppKit does with a
stroke that slows to a stop or starts horizontally (its recordings hold clean flicks only).

**The catch (2), not fixed here.** macOS marks a touch during momentum with the momentum's end
event; our backend drops the system's momentum events (`crates/backend-rune/src/platform.rs`,
`on_scroll_event`) before the renderer sees them, so ours stops only on the next finger event.
Stopping on it means passing that one event to the renderer as a touch that stops a glide in
range and leaves a return past an end alone; at a natural end of the momentum the list has
already stopped, so the same handling is harmless there. On Linux the touch has no such event
at all: our compositor sends the input library's hold instead (D200, T449, "Fingers that rest").
Not in T220: see "Follow-up" at the end.

**Checks.** `--only mac-list` (tests/conformance/mac_list.py): headless, through scroll_trace at 1000
frames a second, against the formulas: 15 flicks from the owner's recording (300 to 4,700 pt/s
of launch) and one past the speed limit, every frame within half a point of the cubic from the
launch the average gives for the same events, and at rest within half a point of `v0 T / 4`;
held pulls at 300, 600 and 900 pt within 0.05 pt of the stretch and flooring to AppKit's
values; returns from 17.5 and 34 pt within half a point; a glide into the top whose stretch
peaks at `0.00912 u`. Drawn, on Linux (`scroll.mac-list.drawn`, in "Glide and stretch"): the same
swipe past the top of the long list and of the short one (196 points tall), the short list's
stretch the formula for its height and the travel the long list's stretch gives (within 10%),
and a flick's drawn path against the cubic (within 3% rms of its distance; the path is read
through the inspect tree every 50 to 100 ms). These hold the default launch.
`scroll.replay.native-flicks` replays the 22 native flicks (above) with the default launch,
nothing set: besides the path's shape, the distance ours covers over each native glide's span
against the distance the native list drew, the median held within 10% (measured 2026-12-18:
median 1.006, from 0.96 to 1.30; the 1.30 is the flick whose path is also the worst fit).
`scroll.launch.default` holds that the default is the fitted launch (each of the 22 flicks
traced with no launch set draws exactly what the fitted launch draws) and that the first launch,
through the switch, still carries a flick about 2.5 times as far after the lift (median of the
flicks' ratios between 2 and 3; measured 2.47, from 1.31 to 4.05), so the default cannot change
without a check saying so.

**Open: the finger deltas on Linux (Q97).** On macOS the deltas we receive already carry the
system's scroll acceleration, and the fitted launch above is fitted to such deltas; on Linux libinput
passes touchpad scrolling without acceleration, so the same hand would launch shorter glides.
Three ways: accept the raw deltas (glides shorter than on a Mac for the same hand); give our
compositor a curve for touchpad scrolling; or add a gain to the launch in the physics. The
second is what was built (T369, below): the compositor owns the mapping. Its values come from
behavior seen from outside only (our own recordings of what our apps received, the measurement
on Linux, public documents, the owner's trial on the hardware), never from another system's own
tables (the owner's direction on T271: clean room).

Measured since (T369): libinput gives a laptop's touchpad about 10.5 units a millimeter of finger
travel, the same at every speed, and a finger's `wl_pointer.axis` is in surface points. The
renderer multiplied it by 12 until the pin of 2026-12-22 (pin-2026-12-22a), so our apps moved about
126 points a millimeter, which is what the owner felt as far too sensitive; they now move by the
points the compositor sends. The compositor owns the mapping from finger travel to points (D200):
`desktop/compositor/src/scroll.rs`, by default T404's curve (slow strokes damped, half the gain
at 130 units a second; fast ones growing toward 2.5 times, half of that at 5000), linear before
it, its values changed on a running session (the compositor's README, "Scrolling"). The checks that drive two
fingers through a session's virtual pointer send 12 times what they sent before, so that the
content travels what it did when they were written.

**History.** Until the owner's choice (T020, 2026-12-17) this was list D of a canvas comparison
of four, beside the classic physics (A: a stretch fitted to AppKit's drawn pulls, `c x / (1 +
c x / 290)` with c 0.079, a return at 11.25 per second, and an exponential glide at 4 per second
launched from 1.9 times the 0.8 average), the platform's glide with our ends (B: the system's
momentum events moved the list after the lift, and our stretch and return took over at an end;
the renderer's `ScrollPhysics::system_momentum`) and the platform's own (C: the system's
momentum, stopping dead at the ends). The inspect request that switched them
(`{op: "scrolling"}`), `KIT_PLATFORM_SCROLLING` and the classic physics were removed with the
choice (T080). The measurements made with them stay above and below, marked.

## A swipe along a control

Two fingers swiped sideways over a slider move its value (T2900; the owner, 2026-12-30: "let me
swipe with two fingers on the brightness/volume sliders to move their values"). An element asks
with `onSwipe` (`crates/backend-rune/src/swipe.rs`); of the library's controls, `Slider` with
`isSwipeable` (a menu's level row is one) and the Control Center's level bars do.

- The stroke's first movement decides. More sideways than up or down, it is the control's until the
  fingers lift: nothing scrolls, at the control's end or when the stroke turns. Otherwise it is
  what is around's, for all of it. A stroke that began elsewhere never becomes the control's, so
  one that scrolls a page goes on when a slider comes under the pointer.
- The value moves by the fingers' travel over the knob's travel, from where it was, as a drag of
  the knob. Past an end it stays at the end, and turning back moves it at once: nothing shows how
  far past the fingers are.
- Nothing coasts: the lift settles the value (`onChangeEnd`), and the page does not glide.
- Another stroke's glide goes on over a control. Ours, a list's own, sends no events: a control that
  comes under the pointer hears nothing of it. macOS's momentum events are dropped by the window
  before any element (below). An element that does get momentum keeps it only after a stroke that
  was its own.
- A mouse's wheel is no swipe: over a slider it scrolls what is around, as before.
- Not every slider: a long form's sliders do not take strokes unless it asks.
- **Natural scrolling.** What we get is how the content is to move, which is the fingers' way only
  with natural scrolling. On macOS the event says whether it is on, and the travel is turned back
  when not. On Linux it is taken to be on, our compositor's default: a client is not told (the
  renderer does not read `wl_pointer.axis_relative_direction`, and the compositor sends none), so
  with `natural_scrolling` off a knob goes against the fingers.
- **Right to left.** `dx` is rightward, as the slider is drawn (it is not mirrored yet, Q86).

macOS, for comparison: Apple documents dragging these sliders and says nothing about swiping them.
That the volume and brightness sliders of its menu bar and Control Center take a two-finger scroll
is from memory and forum posts, and AppKit's `NSSlider` does not on its own. Up and down over them
is not settled; here up and down stay what is around's.

## The system's momentum on macOS

After a flick on a trackpad, macOS sends its own momentum: a begin a few milliseconds after the
fingers lift (6 ms median, 17 at p90, in the owner's recordings), then about one event a frame
until its end. We drop all of it, on every window, in `crates/backend-rune/src/platform.rs`
(`on_scroll_event`, which tells it apart by the event's momentum phase), and the glide after the
lift is our own, from the fingers' speed and our physics ("As a native Mac list"). The physics
also tells the renderer so (`ScrollPhysics::own_glide`, our patch): its macOS host otherwise
chooses the system's momentum over its own glide, and with that momentum dropped a flick stopped
where the fingers left it, which is what the owner met on 2026-12-22 after the move to upstream's
head (T457). `scroll.mac-flick.glides` (`tests/conformance/mac_flick.py`, in the macOS job)
posts a flick through the system with its momentum after the lift and fails if the list does not
go on by our glide's distance for the launch the window measured (within 5%), or if any momentum
event is not dropped; where the machine's session does not take posted input it says UNJUDGED,
and the fork's gate runs it in the macOS test VM instead (`patches/rune/README.md`, step 5).

Against the older pin (before the move to upstream's head), for the same strokes: in the owner's
recording at that pin (2026-12-21), each fast lift went on, until the next touch, by what our
physics gives for the movements the window took (within 10% for 11 lifts of 1,600 to 3,400 pt/s;
less where the list's end came first), and the fixed window matches that physics within a point.
Replayed through a real window in the macOS test VM, the owner's strokes of 2026-12-22 glide 250
to 1,650 pt past the fingers at the fixed pin and 0 at the port's pin without the patch. A replay
is not an exact copy: the system merges and re-times posted events, which changes the speed a
stroke is measured at, so a few replayed lifts went much further than the recording's.

A web view and any other surface has no scrolling of ours: on macOS it is given the system's momentum, and on
Linux the kit makes one for it from the same tracker and glide (docs/web-view.md, "The momentum after a flick").

## Bringing into view

What a program brings into view slides there; what answers the person is there at once. The owner,
2026-12-31, on T102: "let's make it a standard feature of scrollviews to bring an item into view
animated when done programmatically. When after a click, it should remain instant". Every
scrolling part does it, and an app writes nothing.

**What moves:**

- `native.reveal(node)`: an element of a scroll area;
- `native.show(list, { row })` and `{ visible }`, so also the `reveal` prop of `List`, `Table` and
  `IconGrid`;
- the strip of thumbnails, to the page that comes to be marked (`PageThumbnails`);
- `native.show(node, place, true)` with `"start"`, `"end"` or `{ offset }`, which otherwise jump.

**What is at once**, each told apart where the backend can see it:

| Case | How it is known |
| --- | --- |
| After a press or a key: a row cut off that was pressed, the arrows, a typed name, a command | a press's, key's or typed text's event was sent to the app less than a second ago, and no wheel since (`ANSWERS`, `crates/backend-rune/src/moves.rs`: the one place to change) |
| An area or a list that is new, or gets its first rows: a window, a menu, a folder's listing | it had nothing in it before this batch (`Tree::note_standing`, core) |
| Other content in the same list (`contentKey`), another document in the strip | the component says so (`isAnimated` false) |
| The app's first frame, a hot reload, `instantly` | the change lands at once |
| Under Reduce Motion | the renderer's own rule ("Under Reduce Motion", below) |
| A place restored or kept: `{ offset }`, `"start"`, `"end"`, `{ top }`, `native.scrollTo`, a list following its end | places, not items: they jump unless asked to move; `top` and `scrollTo` always |
| What the renderer brings in itself: Tab, the arrows in a group | it only jumps |

So a press anywhere counts, not only one on the item: a button that says "go to" is at once. A
program that answers a press more than a second later moves.

**The move.** A spring with no bounce: the standard's Resize, 0.3 s, for an offset; a row or an
element takes the renderer's own scroll spring, 0.32 s (0.3 s with our patch below). A second
request while it moves turns from where the view is and keeps its speed; one for a row already in
view stops it there. The wheel and the fingers take over, as at any time, and a button of the
pointer going down stops it where it is.

**Far away.** The view does not run through the rows between: it cuts to two views from the target
and travels those, the renderer's rule for every programmatic glide. AppKit's animated scroll
(`animator()` on the clip view) runs the whole distance in its fixed time, so thousands of rows
pass as a blur and are all laid out on the way; this is from AppKit's interface, not measured here.

**Sideways areas jump**, until the renderer carries
`patches/rune/proposed/sideways-reveal-glides.patch`: its reveal glides only up and down. Both
ways by offset (`native.show` with `isAnimated`) moves already.

The sidebar has no way for a program to name a row to bring into view (no `reveal` prop), so
nothing of it moves; its rows under the arrows and a typed name are at once.

**Checks.** `scroll-into-view` part, `reveal-moves.*` (`packages/components/test/reveal_moves.py`).

## Under Reduce Motion

A flick glides as usual when the system asks for reduced motion (T469). The owner, 2026-12-22:
"Glide as usual: the glide is the person's own gesture, not an animation we start".

What runs as it does without the setting, on a touchpad, a mouse that scrolls with phases, and a
touch screen alike (the touch screen shares the path, and the same switch covers it):

- the stretch past an end while the fingers pull;
- the glide after they lift;
- the return from past an end;
- the settle onto a snap point where that gesture ends.

What Reduce Motion still removes, each jumping at once:

- a scroll asked by code (inspect's `scroll`, `Tx::scroll_to_glide`), key paging with it;
- a scroll into view (focus, a reveal);
- a wheel click's smooth step;
- a fling asked by code (`Tx::fling`, unless it asks to keep its glide);
- stick to bottom;
- the re-snap after a touch halts a snap's glide;
- a glide toward an end that shrank under it (left as it was, the coordinator's call).

Where it lives: the renderer, which stopped all of it under the setting by its own design. Our
patch adds `ScrollPhysics::glide_under_reduced_motion` (off in every preset; `patches/rune/README.md`),
and kit sets it beside `own_glide` (`crates/backend-rune/src/platform.rs`, `scroll_physics`).

The checks force reduced motion through the hook the renderer reads for the system's setting
(inspect's `reduced_motion` in our apps, `Cx::reduced_motion`), never through a system setting:

- `flick.NAME.reduced-motion` (`packages/components/test/flick.py`, under our compositor): each
  paced flick travels within 3% of its travel with the setting off. Without the switch they went
  370, 405 and 244 points against 4,570, 3,178 and 843.
- `flick.code-scroll.jumps`: a scroll asked by code has jumped 120 ms after it was asked, where
  without the setting it is still under way (`flick.code-scroll.glides`).
- `scroll.mac-flick.glides-reduced-motion` (`tests/conformance/mac_flick.py`, the macOS job): the
  flick through the system glides by the same formula with the window asking for reduced motion.

GitHub's macOS runners have Reduce Motion on, and the workflow turns it off before the flick
check. No macOS check ever judged the path without a glide: under the setting, the flick check
said UNJUDGED.

## The system's glide events (history)

Measured on the owner's recordings of a real trackpad (2026-12-16; 842 flicks across six
recordings), for the classic physics, which followed the system's glide rather than a native
list's. The momentum events macOS sends after a flick start well above what the finger events
show: about 1.6 times the fastest finger event, about 1.75 times an average of the last two or
three; no average of the finger events predicts that start better than a quarter either way per
flick. The classic physics launched at 1.9 times the 0.8 average to match it, and its check
(`scroll.replay.owner-flicks`, 48 flicks) held our glide's start, distance, time and speed at
0.25 s against those events' medians. A native list does not draw those events: it only starts
its own glide on the first of them, and stops when they end ("As a native Mac list"). The check
was replaced by `scroll.replay.native-flicks`, against what a native list drew.

## The overlay scroll bar

Every scrolling element draws an overlay scroll bar: a scroll area on either axis, a virtual
list, a template list and a multi-line text field, whose text scrolls in a box of its own (T2738;
the bar reads and sets that box's place, so there is one; a press on it leaves the field its focus, caret and
selection; `scroll-bar.field.*`). An element turns its bar off with `scrollBar={false}` (the core's
`no_scroll_bar`). Its size, timing and colours are the `--scroll-bar-*` tokens of
`design/theme.css`, which the core reads (`theme::scroll_bar`) as it reads the caret's. The
backend draws it with the renderer's scroll bar component set to those tokens
(`crates/backend-rune/src/scroll_bar.rs`). The component's gap from the edge, an overlay shown
whatever the system's preference, the pointer anywhere over the strip holding and widening the
bar, the widening's speed, the track painted as a pill under the thumb, the three holds (after a
scroll, counted from the fingers lifting; after a glide; after the pointer leaves), AppKit's page
the thumb in whole points and its shrinking past an end are opt-in settings of the renderer that were added for this. The canvas entry
"Scrolling / Scroll bar" shows it, and the lists of "Scrolling / Glide and stretch" have it. The
conformance check `scroll-bar` (`tests/lib/scroll_bar.py`) reads it from pictures.

AppKit's overlay scroller (`NSScrollView`, overlay style, 400 by 600 point list, macOS 27 test
VM at scale 1), recorded every frame by the reference app (`tests/bench/appkit/akref.swift`, the
knob's rectangle and the scroller's own knob and track alpha) and read from screen captures:

| | AppKit |
|---|---|
| Knob | a pill 6 points wide, 3 points in from the right edge, its track 3 points in from the top and bottom |
| Knob length | the visible share of the track, floored to a whole point, its place rounded to one; 26 at the shortest (600 of 140,000). Measured on 3 list heights by 4 lengths, at rest at three offsets, and on a list set 40 points in from the window's edges: every length is `floor(track × visible / content)`. A list that reaches the window's bottom edge keeps its knob 10.5 points clear of the window's rounded corner instead of 3 (the track 7.5 points shorter, so 41 rather than 42 for 600 of 8,400, and the knob 11 points from the bottom at the end); one set in from the edges is 3 from both ends |
| Past an end | it shrinks by the share of the list the stretch leaves empty, held against the end it is stretched past, while pulled and while it springs back: its length is `max(26, floor(track × (visible − stretch) / content))`, its top on the track's top (stretched at the top) or its bottom on the track's bottom (at the bottom). Fitted on 1,075 frames of 50 pulls (contents 1.2, 1.5, 2, 4 and 20 times the list, pulls of 10 to 900 points at both ends, during the pull and the return): 1,070 exactly, the other 5 within a rounding (141.995 floored to 142). A 900 point pull stretches only about 60 points at the top and 84 at the bottom, so a long knob loses a lot (483 to 435 for 728 of content) and a short one stops at 26 |
| Colour | light appearance: black at 0.50; dark appearance: white at about 0.55, whatever the content under it |
| Showing | on the first scroll event's frame, at full opacity, with no fade in; a wheel notch shows it on the frame that moves the list |
| Hiding | after a drag: full until 0.55 s after the last event (the fingers lifting, however long they rested), then a fade of about 0.22 s, slow at both ends (gone 0.77 s after the lift); after a wheel notch: the fade starts about 0.65 s after the event; after an edge springs back: 0.53 s after it settles; after a flick: the fade starts 0.70 s after the content stops moving (two captures), which is 0.05 to 0.18 s after the momentum's last event (those last events carry deltas under a point, about half a second of them) |
| Pointer over the edge, knob hidden | nothing: the pointer alone does not bring a hidden knob back |
| Pointer over the edge, knob showing | the knob widens from 6 to 11 points in about 85 ms, toward the content (its right side stays), and a track appears at once: an 11 point pill of black at about 0.05 (white at about 0.05 in the dark appearance), the length of the viewport less 3 points at each end; the knob stays while the pointer is there; after the pointer leaves it is full for 0.80 s, then fades over about 0.21 s (gone 1.02 s after) |
| A click on the track | a page toward the click: 590 points for a 600 point list (the list's height less 10), animated over about 0.16 s; the knob widens to 11 at once. Held, it pages again and again, faster, until the knob reaches the pointer. This is the system's default ("Jump to the next page"); the other setting jumps to the spot clicked, and the renderer's component follows that setting on macOS |

### Ours against AppKit

The same gestures in the macOS test VM (dark appearance, scale 1, load 3.6 to 4.3): screen
captures of both windows at the same moments, and each side's own frame log on the clock of the
gesture's first event (AppKit's: its knob alpha every frame; ours: when the content last moved).
The drawn details are from the Linux check (`scroll-bar`, light and dark, scale 1), against
AppKit's numbers above:

| | Ours | AppKit |
|---|---|---|
| Knob | 6 points, 3 from the edge, white at 0.55 (dark), black at 0.50 (light) | the same, to the pixel |
| Length and place | the visible share of the track floored to a point, its place rounded (46 points for 364 of 2,800 on Linux, as the rule gives) | the same rule; a list that reaches the window's bottom edge also keeps 10.5 points clear of the window's corner, which ours does not (41 against our 42 for 600 of 8,400 there) |
| Shown | on the frame that moves the list, at full strength (Linux: 35 to 47 ms after the wheel event, the first picture taken) | the same |
| After a wheel notch | the fade starts 0.55 s after the content's last move | about 0.65 s after the event |
| After a slow drag | the fade starts 0.55 s after the fingers lift (2.86 s into the drag against AppKit's 2.87; held through 0.4 s of resting fingers on Linux) | 0.55 s after the lift |
| After a flick | the fade starts 0.7 s after our glide stops (Linux: between 0.68 and 0.80 s by the closest of 15 readings); a flick that runs past an end and springs back is no glide's stop, and is held the plain 0.55 s (between 0.51 and 0.63 s) | 0.70 s after the content stops; AppKit's glide stops a second sooner in this flick (1.05 s against our 2.01 s), so its bar goes sooner: the glide's length, not the bar |
| Pointer over the edge, hidden | nothing | nothing |
| Pointer over the strip, shown | the knob widens to 11 points (a 0.085 s spring) over an 11 point pill track at 0.05 (0.053 measured), held while the pointer is there | the same; the track at once |
| Pointer leaves | full for 0.8 s, then the fade: gone 0.99 s after (Linux) | full for 0.80 s, gone 1.02 s after |
| Click on the track | a page of the list's height less 10 points (354 of 364), gliding on a 0.24 s spring (66% of the way 0.05 s in, on Linux); held, it pages on from where the last page lands until the knob reaches the pointer | a page of the height less 10 (590 of 600), an ease over about 0.17 s (49% at 0.08 s, 78% at 0.11 s); held, it pages on, faster and faster |
| Dragging the knob | the list follows the knob (travel ratio), exactly (624.6 for 80 points) | the same |
| Past an end | the same rule, on every drawn frame (`scroll-bar.shrinks-past-an-end`: the long and the short list, both ends, pulled, held and released): on Linux, 46 to 37 points for the long list and 332 to 269 for the one that barely overflows at 69 points of stretch, as the rule gives, held at the end and back to its length at rest | the rule above |

What could not be matched, and why:

- **The window corner.** AppKit keeps a list's knob clear of the window's rounded bottom corner
  when the list reaches the window's bottom edge, by itself. Ours knows its own element's corners
  only (see "Insets" below): a list that reaches a window's corner is told with an inset (the
  canvas's stage does), until our window frame is designed and can say so itself.
- **The page's curve.** AppKit eases each page over a fixed 0.17 s; ours is a spring, fitted
  (0.24 s) to be within about a tenth of the page of AppKit's at every frame, a little ahead early
  and behind at the end.
- **Repeats while held** come every 60 ms after a 0.3 s wait, at a steady rate; AppKit's speed up
  as the press goes on (about 3,800 points a second over the first 0.4 s, then 11,600). Not
  measured further.
- **After a wheel notch** ours starts to fade about 0.1 s sooner: the hold counts from the
  content's last move, and our notch's glide ends about when AppKit's event is sent.
- **The horizontal bar** sits as AppKit's does (6 points, 3 from the bottom edge); its length
  could not be read from the captures (a white knob over white columns).
- **Fingers that rest longer than the hold** (0.55 s) let a shown bar fade while they rest; the
  lift then leaves it to fade. AppKit's in that case is not measured.

### Insets

A scrolling element can leave room at each end of its bar's track, as a scroll indicator inset
does: `scroll-bar-inset-t-*` and `-b-*` (the vertical bar's top and bottom), `-s-*` and `-e-*`
(the horizontal bar's start and end), `-y-*`, `-x-*` and the bare form for both ends of one bar
or all four, and `scroll-bar-edge-*` to move the bars further in from their edges
(`packages/style/README.md`). The room is measured from the element's edge. The knob runs, is sized
(the floor rule, on the shorter track) and shrinks past an end between the insets; the track and
the hover pill are inset with it; a click on the track still pages by the list's height (the
content still scrolls under a bar laid over it). The renderer's opt-in `track_ends` carries it.

**No rounded corners, no inset (T176).** The owner, 2026-12-18: "When there are no rounded
corners, the scrollbar insets should be 0." So the track has no gap of its own at an end. **Nothing
is written by who draws a list** (T2336; the owner, 2026-12-28: "The scrollbar in the popped out
folder needs to be rounded corner aware. And we need a standard way to deal with this so that we
don't keep on re-implementing the same thing."). Each end's room, from the element's edge:

1. what is written there (`scroll-bar-inset-*`), exactly, but never less than a corner's clearance;
2. otherwise the largest of: the clearance of a rounded corner of the list's own; what the rounded
   corners of the boxes around it ask ("Corners of a frame", below); and its content inset, where
   something lies over that ("The content inset");
3. otherwise 0: the knob reaches the edge.

AppKit keeps 3 points at a plain end (the table above); ours departs from it by the owner's rule.
One written inset is a look, not a clearance: a sidebar in the unified layout ends its bar 2 points
inside the content card's top and bottom lines (T298; the owner chose it from pictures of the bar at
both ends, since a thumb on the lines read as running past the card's rounded corner;
design/components.md, "Scroll edge treatments"; `packages/components/src/sidebar-ends.ts`).

AppKit, measured on a 400 by 600 point list (macOS 27 test VM, every window style it has: titled,
with a toolbar, full-size content, an expanded toolbar, a utility and a HUD panel; the window's
corner radius is 16 points in all of them):

| Case | Where the knob's track runs |
|---|---|
| A list that reaches the window's bottom edge | from 3 below its top to 10.5 above the bottom: the scroller ends 7.5 points up, clear of the window's corner, plus the knob's own 3 |
| A list set 40 points in from the window's edges | 3 from both ends: no corner to clear |
| Under a toolbar, full-size content (`automaticallyAdjustsContentInsets`) | from 3 below the toolbar (the content inset, 48 or 66 points, is also the scroller's) |
| A bar 30 points tall laid over the bottom (`contentInsets.bottom = 30`) | to 33 above the bottom: the content inset, not added to the corner's 7.5 |

`scrollerInsets` stays zero in every case: AppKit moves the scroller by the content insets.
Ours: an end's room is the larger of its inset, the corner's clearance and the content inset, as
AppKit's bar over the bottom shows.

**The content inset (T128).** A scrolling element's padding is a content inset: its content
starts that far in and scrolls through it. **The bar follows it only where something lies over it**
(T2336): an element out of flow (`absolute`), drawn after the list and beside it or beside a box
around it, that covers the padding where the bar runs, as a header over a thread does. Then the
knob's tip at rest is level with the first row seen (AppKit puts its knob 3 points beyond a content
inset; we put it level with the content, by the owner's request: "the scroll bar at the top is not
aligned with the first item in the list"). A list's own room, with nothing over it (a card's 8
points above its grid, a List's 3 above its rows, the room above a composer that stands below the
thread), moves nothing: the owner, 2026-12-28: "Scrollbar doesn't end at the right place at the top
(there's no rounded corner at the top, it should end higher)." An element laid over a list by other
means (a negative margin, a popup) is not seen: write the inset. Held by
`messages.thread-bar-starts-with-first-row` (a header) and `messages.thread-bar-ends-at-the-list`
(a plain padding), `scroll-bar.corner.frame-room` and `-over`, and the backend's unit tests.

**The corner's clearance.** A scrolling element whose own corners are rounded keeps its knob
clear of them, at the ends on the bar's side (top right and bottom right for
the vertical bar, bottom left and bottom right for the horizontal one): the knob's tip is
`max(3, r − 5.5)` from the end for a corner of radius `r`.
The derivation: AppKit's knob (6 points wide, 3 from the side) stops 10.5 points from the end at
the window's 16 point continuous corner, which leaves 2.6 points between the knob's cap and the
curve, measured along the curve's normal. Keeping that gap for other radii (the renderer's
continuous corner, a superellipse 1.25 r long of exponent 2√2, and a circular one) gives tips of
5.1, 6.8, 10.5, 14.3 and 18.3 points for continuous corners of 10, 12, 16, 20 and 24, and
5.3, 6.9, 10.3, 13.8 and 17.4 for circular ones: `r − 5.5` is within half a point of both from
10 to 24 points, a little generous for circular ones, and 0 under 8.5. Only the one radius of
AppKit's could be measured (every window has 16), so the gap is a choice fitted to that sample.
**Corners of a frame.** A box around a list that has rounded corners and shows them (it clips, or
paints a fill, a gradient, a border, a ring or a shadow) is kept clear of where the bar meets its
corner, and so are the window's own corners: the `window_radius` of its frame and, on macOS, the
system's 16 points at the bottom where none is declared (the canvas's window). A maximized window
on Linux and a full-screen one have none; a tiled window is not told apart and keeps the clearance.
On Linux a window with the compositor's own title bar is taken as square. From a frame of
radius `R`, for a list whose bar's side is `dx` in from the frame's and whose end is `dy` in from
the frame's end:

- the corner there is `r = R - dx` (nothing when `dx >= R`: the bar does not reach it);
- the end needs `max(3, r - 5.5)`, less what of `dy` is more than `dx`: equal room at both, as a
  border's or an even padding's, is the same corner within the other, measured from the list's own
  end;
- a list longer than the frame, which crops it, ends its bar inside what is seen.

Of several frames the largest need counts. The search stops at an overlay, which is drawn apart
from what opened it. It is the backend's (`crates/backend-rune/src/corners.rs`): the build keeps the
frames and what is laid over on its way down, and a list reads where layout put them. The view runs
once more, before the frame is drawn, when an end changes, so a list's first frame is right.
Layout places are used, not the frames of an animation: a bar stands where its list is going.

**It does not hold in a popup with a surface of its own**: every anchored menu, popover or panel
of a shell surface (the menu bar, the dock), and any overlay with `KIT_OVERLAY_SURFACES=1`. Its
element is laid out by the popup's own runtime, and the search reads the window's layout, where
those boxes are not. There a list keeps clear of its own rounded corners only: give it the
frame's, as the dock's folder card does, or write the inset. A long menu draws no bar. (Read in
the code, not run.)

Also not seen: a frame around a list made inside a virtual list's row; right-to-left, which the
kit does not lay out yet. `scroll-bar-corners-none` on the scrolling element turns the search and the own
corners off: then only the insets written count (`scroll-bar-corners-none scroll-bar-inset-y-0`
puts the knob on both ends of a rounded list). Held by `scroll-bar.corner.*` and the backend's unit
tests.

The check `scroll-bar.inset.*` (entry "Lab / Scrolling / Scroll bar: insets"): on a list with 20 point
continuous corners and one under a 44 point bar, the knob stays between the insets near the top,
at the end, dragged up past the top, and stretched past either end, where it is held against the
inset end.

## The scroll area's role

Leave the role off `<scroll>` to expose a scroll area to assistive technology. On a plain
`<scroll role="none">`, the contents still appear in the accessibility tree but the area itself
does not. Trackpad and touch drags scroll it as usual, including the stretch and return when
`bounce-always-y` is set and the content fits.

**Known limitation (T2801).** With `role="none"`, the accessibility tree can report the contents
at their original positions even after they move. Leave the role off when those positions matter.
To check movement, ask the [inspect interface](backend.md#the-inspect-interface) for the child’s
drawn bounds with `drawn`.
The backend test `scroll_with_role_none` (T2792) compares drawn positions with and without the
role for both inputs, during a drag and after release.

## Bounce when the content fits

`bounce-always-y`, `bounce-always-x` and `bounce-always` (off by default) let a `<scroll>` whose
content fits still stretch under a trackpad or touch drag and spring back, as UIKit's
`alwaysBounceVertical` and `alwaysBounceHorizontal` do. Without them the renderer skips a
viewport with nothing to scroll and hands the gesture to a scrolling element around it, or to
nothing; with them that viewport takes the drag on that axis and stretches as the end of a long
list does, in both directions, with the same curve and the same return (the travel past its
ends is all of it). Details:

- No scroll bar shows: there is nothing to scroll.
- A mouse-wheel notch does not bounce, here or at the end of a long list.
- Nested: the inner element that bounces takes the drag, so a short list inside a long page
  stretches itself rather than scrolling the page. UIKit does the same (the innermost view whose
  pan recognizer begins wins); AppKit has no such option and was not compared.
- A list's insets (`scroll-bar-inset-*`) still hold for the bar where there is one.
- The virtual lists take it too, written on the list (`<TemplateList className="... bounce-always-y">`);
  List and Table take a `shouldBounce` prop that puts it on their rows (off by default), or, when
  they have none, on the area their empty state stands in, and
  Sidebar the same prop, on by default: a sidebar stretches under a drag whether or not its rows
  fit.
- A multi-line field scrolls inside itself, and `bounce-always-y` on it does the same there:
  `<DocumentEditor shouldBounce>` (off by default). A drag of the pointer over the text still
  selects it: only a trackpad or a touch scroll stretches.
- Which views stretch when their content fits, kind by kind, is in one table under "Both ways"
  ("One behavior, one way or both").
- AppKit: an `NSScrollView` whose content fits stretches under a two-finger drag by default.
  Its `verticalScrollElasticity` is `automatic` unless set, and that behaves as `allowed`; only
  `none` stops it. In the test VM, a five-row list in a 600-point view, pulled 150 points,
  stretched 12 points down and 15 up with `automatic`, 11 and 15 with `allowed`, and not at
  all with `none`.

The check `bounce.always` (entry "Scrolling / Bounce when it fits"): two fingers drag 960 points
over a five-row list with `bounce-always-y`, the same list without it, and a 100 row list at its
top, down and then up. The first stretches as far as the long list at its top, within 15%, both
ways, shows no bar and comes back to rest; the second never moves. `bounce.always.lists` does
the same on "Bounce when it fits: lists": a five-row List with `shouldBounce` and a five-row template
list with `bounce-always-y`, each beside the same list without it. `bounce.always.empty` does it on
"Bounce when it fits: empty": a List and a Table with no rows and `shouldBounce`, each beside the
same without it, the stretch read from where the empty text is drawn. `bounce.always.editor` does it on
"Bounce when it fits: editor", a `DocumentEditor` of one line with `shouldBounce` beside one
without, and then `.selects` (a drag of the pointer over that line selects it, moves nothing, and
what is typed replaces it) and `.long-bar` (100 lines with `shouldBounce` keep their bar).

## Both ways

`<scroll horizontal vertical>` scrolls both ways (a canvas, a large image, a wide table);
`horizontal` alone scrolls horizontally and neither flag vertically, as before. Its `panning`
says what a two-finger trackpad gesture does over it:

- `"locked"` (the default): the gesture moves the axis it mostly goes along, and only that one.
  The renderer picks the axis from the first point of movement (`|dx| > |dy|` horizontal,
  otherwise vertical) and keeps it for the whole gesture and its glide. A list or a table
  wants this: a drag down a column does not drift sideways.
- `"free"`: both axes follow the fingers from the first movement, in any direction, as a design
  tool's canvas does. The canvas's own stage uses it.

A mouse wheel and the keyboard are the same either way. In Rust, `Props::vertical` and
`Props::panning` (`Panning::Locked`, `Panning::Free`).

**What AppKit does,** measured in the macOS test VM (`akref --both`, with `--free` for
`usesPredominantAxisScrolling` off, over a 4,000 by 4,000 point grid in 600 by 500; the fixtures
are in `tests/data/scroll-both/`):

| Gesture | Locked (AppKit's default): ends at | Free: ends at | The fingers' path |
|---|---|---|---|
| diagonal, 240 by 120, held, lifted | 240, 0 | 240, 120 | 240, 120 |
| curve: up, then turning left, held, lifted | 55, 182 | 82, 202 | 82, 202 |
| diagonal flick (200 by 100, then momentum) | 650, 0 | 648, 277 | |

- Locked, AppKit decides per event: each event moves its own dominant axis only, so a curved
  path moves both axes, one at a time. Ours decides once per gesture, so the same curve moves
  only the vertical axis. A known difference, kept: per-event switching makes a list drift.
- Free, AppKit's offsets follow the fingers' path exactly, frame by frame.
- Free, the glide after a flick is two glides, one per axis, each from its own speed: the
  diagonal flick's fingers went 2 to 1, its glide went 2.53 to 1 (the cubic glide's distance
  grows as the speed to the 4/3), and the slower axis stopped first. Ours does the same.

**Ours, free** (`runtime/scroll/free_pan.rs` in our fork, `El::free_pan`): each axis follows the
fingers 1:1 and stretches past its own edges with the list's stretch; when the fingers lift,
each axis is released from its own speed with the list's launch and glides on the list's cubic,
or returns from past its edge with the list's return, independently. An axis that stays still
while the other moves counts as still, so a flick that turns from vertical to horizontal glides
further horizontally. Only a trackpad pans freely: a touchscreen's pan stays locked (not
designed yet).

The check `pan-both` (conformance, headless, `tests/lib/pan_both.py`) replays the fixtures:
locked moves one axis only; free follows the fingers at every frame and rests where they
stopped, as AppKit; a diagonal flick's two glides keep AppKit's proportion within 15% and each
is what that axis alone would glide; a flick into a corner stretches and returns the axis that
reached its edge while the other still glides; and a vertical-only list under a mostly
horizontal gesture stays still. AppKit's glide lengths are not compared: the momentum it was
sent in the VM is scripted. `pan.live.locked` and `pan.live.free` (in the `scroll-bar`
conformance run) drag diagonally over the canvas entry "Scrolling / Panning both ways" in a
real session. The feel under a real trackpad has not been compared.

### Both ways: at the edges

The owner, 2026-12-18, on the canvas's stage: "It mostly works, but I think we need an agent to
look into the behavior at the edges, it's kind of buggy. (When rubber banding and such)" (T220).
Measured headless (`scroll_trace`'s two-way grid, 600 by 500 over 4,000 by 4,000, panning free)
against AppKit's two-way scroll view with `usesPredominantAxisScrolling` off in the macOS test VM
(`akref --both --free`, the same scripted gestures, 120 Hz), and by replaying the owner's own
gestures on the canvas (a recording of 2026-12-18) against a 900 by 650 stage over a 1,400 by
1,000 entry:

| Gesture | AppKit | Ours before T220 | Ours with T220 |
|---|---|---|---|
| Pull 240 pt past the left edge while moving 160 pt down, held, lifted | x stretches to 17 pt while y follows the fingers exactly; x returns | x stays at 0 the whole way (y follows) | x to 17.5, y follows, x returns |
| Pull 240 pt past a corner | 17 and 17, both return | nothing moves | 17.5 and 17.4, both return |
| Pull 200 pt out, turn back 400 pt without lifting | the stretch shrinks as soon as the fingers turn | x still for the 200 pt the fingers come back, then it jumps into motion | the stretch within 1 pt of AppKit's at every frame |
| Fingers back down during the return, still, lifted | holds where caught (-4), then returns | (no stretch to catch) | holds at -4.7, then returns |
| Flick back towards the content from a stretch, lifted while still past the edge | glides on into the content | (no stretch) | glides on (282 pt in; 71 pt when only the stretch was fixed) |
| A glide into an edge or a corner | y stretches about 20 pt and returns; x stops at its edge (below) | each axis stretches and returns on its own | unchanged |
| The owner's 21 s of diagonal swirls on the stage | | 68 frames where the content did not follow the fingers, by up to 74 pt | 9, all on a lift (the glide's first frame) |

The cause was in the renderer (`runtime/scroll/free_pan.rs`): a free pan wrote the stretched
offset, but each frame's step then clamped an axis that was not gliding back into range, since
nothing told it that fingers held the view (a pan locked to one axis is held by the touch's own
state). A glide into an edge stretched, so it "mostly worked". The fix
(on the fork since `pin-2026-12-18e`; kit/patches/rune/README.md, "Scrolling: free panning at
the edges") keeps both axes where the fingers
put them while they pan (and follows a change of the content's or the view's size then), and
starts a return from a stretch that the fingers leave moving back towards the content at the
speed that crosses the edge as a glide from the fingers would, so the content glides on. A view
that scrolls one way and a two-way view locked to one axis do not go through it.

The checks (conformance `pan-both`, `tests/lib/pan_edges.py`, fixtures in
`tests/data/scroll-edges/`): `pan.edge.pull`, `pan.corner.pull`, `pan.edge.reverse`,
`pan.edge.catch`, `pan.edge.flick-in`, `pan.corner.flick-in`.

Differences kept:

- **A glide into the left edge.** With scripted events AppKit's x stops at its edge, where y
  stretches and returns; ours stretches either axis. AppKit's glides from scripted events are
  its own (it glided 1,094 pt from finger events alone), so this is not taken as the reference.
- **A size change while stretched.** AppKit keeps the stale offset while the fingers rest and
  jumps to the new edge in one frame when they lift; ours springs back to it.
A content that fits on an axis (the stage with a small entry) stretched both ways under free
panning after that round. AppKit's default stretches vertically always and horizontally only
when the content is wider than the view (measured: a 400 point wide document in a 600 point view
does not move sideways; with elasticity allowed it stretches 17 pt). The owner chose AppKit's
rule (2026-12-21: "Let's do the macOS thing where it's only vertically"), below.

### One behavior, one way or both

The owner, 2026-12-21: "I want the same behavior, the same values, and the same behavior between
normal scroll views and dual axis scroll views. So we need to unify this." (T220.) A view that
pans both ways is a view that scrolls one way with a second axis: the same stretch, return,
glide, stop, catch and flick back out of a stretch, from the same values, on each of its axes.

The values were already one set: one physics for every view, chosen in one place
(`crates/backend-rune/src/platform.rs`, `ScrollPhysics::MacList`, the renderer's
`APPKIT_NATIVE` with the fitted launch), and the stretch (`rubber_band_in` over the view's
length), the return (`rebound`), the glide's curve (`glide_step`), the launch
(`VelocityTrack::release_for`) and the hand-over from a glide to the return at an end were the
same functions. The code around them was two paths in the renderer: a pan locked to one axis
(`runtime/scroll/trackpad.rs` and `touch.rs`: the one-way views, and a two-way view locked to an
axis) and a free pan (`runtime/scroll/free_pan.rs` and the elastic coast of `fling.rs`). Read at
the pin 51400f37 and measured with the same finger events over each (`scroll.same.*`, below):

| Where the paths differed (pin 51400f37) | One-way, and two-way locked | Two-way free | Now |
|---|---|---|---|
| A flick back out of a stretch: fingers lift past the edge while moving back towards the content (`touch.rs:498` against `free_pan.rs:226`) | the return alone: the content stops 71 pt in | glides on: 282 pt in | one function for both, `scroll_touch::lift_speed`: 282 pt in for both |
| Where a glide stops in range (`touch.rs:621`: 1 pt/s; `fling.rs:168`: 10 pt/s) | runs to 1 pt/s | stopped 0.14 s sooner, 0.27 to 0.31 pt short | one coast function for both, `scroll_fling::step_elastic_coast`, its stop chosen by what let go: 1 pt/s for trackpad fingers on either path (`CoastBrake::Trackpad`), 10 pt/s for a touchscreen and `Tx::fling` (`Touch`) |
| Two copies of the coast (`touch.rs:577` to `641`, `fling.rs:89` to `182`) | its own | its own | the one-way coast calls the shared one |
| A return that fingers caught and let go without moving (`trackpad.rs:715`) | went back as from rest, `(s0 + 12.5 s0 t) e^(-12.5 t)` | `s0 e^(-12.5 t)`, as from any still hold | `s0 e^(-12.5 t)` for both (1.71 pt apart before) |
| Content that fits (`free_pan.rs:79`, `109`, `163`, `204`) | the table below | stretched both ways | the table below |

What is left differs because there is a second axis: a free pan counts an event that moves only
the other axis as a still movement on this one (so a flick that turns from vertical to
horizontal glides on horizontally), it does not lock to an axis, and a two-way view has no snap
points. A two-way view locked to an axis takes the one-way path itself.

**Content that fits: the rule for each kind of view**, after this change. AppKit's default
elasticity, "automatic", stretches vertically always and horizontally only when the content is
wider than the view; "allowed" stretches either way, "none" neither.

| View | Pulled vertically, content fits | Pulled horizontally, content fits | Content larger than the view |
|---|---|---|---|
| Scrolls one way, vertically (`<scroll>`, List, Table, the virtual lists) | stretches only with `bounce-always-y` (List and Table, with rows or none: `shouldBounce`; Sidebar: on by default, T267) | | stretches at both ends |
| Scrolls one way, horizontally (`<scroll horizontal>`) | | stretches only with `bounce-always-x` | stretches at both ends |
| Both ways, locked (the default `panning`) | stretches only with `bounce-always-y` | stretches only with `bounce-always-x` | each axis at both ends |
| Both ways, free (`panning="free"`, the canvas's stage) | **stretches, as AppKit's** | **never** (with `bounce-always-x`, it does) | each axis at both ends |

The free two-way view follows AppKit's default, by the owner's choice above. The one-way views
keep the opt-in, unlike AppKit's default, for two reasons that are the owner's to weigh: a view
that stretches when its content fits takes the drag from a scrolling view around it ("Bounce when
the content fits", nested), so a short code view inside a page would stop the page from
scrolling under the fingers; and the owner asked for bouncing component by component (T267: the
sidebars and the Tasks app's list).

The checks (`pan-both` group, `tests/lib/pan_same.py`): `scroll.same.<gesture>` runs each of 16
gestures over a one-way list (600 pt tall), a free two-way view and a locked one of the same
length, and requires the same vertical offset within 0.01 pt at every frame: AppKit's scripted
drags, pull past the top, regrab and glide into the top (`tests/data/scroll`), the two-way
view's edge gestures turned onto the vertical axis (a pull, a turn back, a catch during the
return, a flick back out of a stretch), three of the owner's real flicks and one after resting
fingers, a touch that catches a glide, and a second flick during a glide. With the pin, the
locked view matched the list on all 16 and the free view differed on 9 (the flick back, the
caught return and every glide's end); with the change, all 16 match. `pan.fits.small` (a 400 by
300 entry on a 600 by 500 stage, pulled diagonally: the stage stretches 11 pt vertically and
does not move sideways; it moved 11 pt sideways before), `pan.fits.small-flick` (a sideways flick
moves nothing; 17 pt before) and `pan.fits.wide` (a 1,000 by 300 entry stretches both ways). All of this is in the renderer
since pin-2026-12-21d (patches/rune/README.md, "Scrolling: one path for every view").

## Frames on Linux: the sidebar check

On the Linux build machine (CPU painter, headless compositor), a fling over the canvas's
sidebar draws 44 to 49 frames of the 65 to 68 due, with gaps of up to about 100 ms. The missed
frames are waits, not work: the drawing thread spends 1.7 to 3.8 ms of CPU per frame it draws,
and the compositor about 10 ms over a whole fling (`canvas.sidebar-scroll` reports both, per
thread, from `/proc`). The wait is in the pacing between the CPU frame host and the headless
compositor. It is left there for now; the renderer's frame log, which would time each stage,
is written only on the GPU path.

## What the virtual machine cannot measure

- **Real momentum.** macOS makes momentum only from a real trackpad, so every glide in the
  virtual machine's fixtures is scripted, and so is AppKit's launch there. The launch is fitted
  on the owner's recordings of a native list instead ("As a native Mac list").
- **120 Hz.** The virtual machine's display runs at 60 Hz, and it reports no present times
  (Metal's `presentedTime` is always 0). The recorder logs the display's rate (`enc` lines) and
  each frame's present time (`pr`) so the owner's recordings answer it.
- **Scale 2.** The virtual machine runs at scale 1, so pixel snapping at 2x is not compared.
- **Feel.** For a person to judge.

## Window states (macOS)

Measured in the virtual machine with no input, the canvas started as `open-mac --background`
starts it:

| Window | Inspect act drawn | Inspect scroll drawn | Hot update drawn |
|---|---|---|---|
| Active | 1 ms | 2 ms | about 150 ms after the save |
| Visible, not key | 0 to 31 ms | 3 ms | 54 to 162 ms |
| Covered whole | not until uncovered | not until uncovered | not until uncovered |
| Uncovered | everything queued lands in the first frame, within 4 ms of the system saying so (64 to 89 ms after the cover closed) | | |
| On another Space | not verified | | |

A covered window draws nothing, by the system's and the renderer's design. Its inspect tree
stays at the last frame, and the inspect `snapshot` renders offscreen instead. The `redraw`
conformance check covers the first two rows on macOS and Linux.

## Follow-up

What T220's review of a plain list against AppKit found and left (2026-12-21), each to be placed
as its own task:

- **Fingers that touch during a glide, on macOS.** Ours stops 41 to 110 ms later than AppKit
  (median about 60), so the list runs a median 3 pt further, up to 40. On Linux it is done
  ("Fingers that rest", T449): a two-finger hold reaches the trackpad's catch. On macOS the same
  catch could take the system's momentum-end event, which the backend drops today
  (`crates/backend-rune/src/platform.rs`, `on_scroll_event`): in the renderer's macOS view, a
  momentum phase that ends becoming a scroll start and its cancel, as the hold does. The risk to
  measure first: the system's momentum also ends on its own, and if our glide outlasts it, that
  end would stop ours early.
- **The delay from an event to the screen.** Its median matches AppKit's (43.3 against 43.6 ms),
  but 18% of our frames reach the screen two or more refreshes after the one aimed at: the
  presenter's pacing, not scrolling. For the weekly performance review.
- **A vertical stroke whose first movement is horizontal** scrolls nothing over a vertical list,
  because the axis is picked from the first movement: 7 of 2,447 of the owner's vertical strokes.
  What AppKit does with such a stroke is not measured.
