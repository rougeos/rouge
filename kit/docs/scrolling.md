# Scrolling: ours against AppKit

The framework's own trackpad scrolling follows classic macOS (D63): the model and its values
are in docs/backend.md, "Scrolling physics". This page says how close it is to AppKit's
`NSScrollView`, gesture by gesture, how that is measured, and what is not measured yet.

## Recording and comparing

A native list to feel beside ours, on a Mac: `kit/apps/canvas/dev/open-appkit-ref` opens a plain
AppKit `NSScrollView` (overlay scroller, 60 rows of 28 points) in a small floating window, the
size of one list of "Scrolling: compare" when that entry is open, and records its events and
frames to `build/scroll/appkit-ref-*.jsonl` (`--stop` closes it).

On a Mac, under real fingers (the owner's recordings):

1. `KIT_SCROLL_RECORD=build/scroll/rec.jsonl kit/apps/canvas/dev/open-mac`, open "Scrolling: compare", keep the window visible, scroll each list.
2. `python3 kit/tests/bench/scroll_analyze.py build/scroll/rec.jsonl` per gesture: latency, glide, stretch, return, frames presented against due at the display's rate.
3. Add `--replay target/release/examples/scroll_trace` to run the same finger events through our physics headless, for a gesture made in the platform's list.

The recorder's lines are described in `crates/backend-rune/src/scroll_record.rs`. A window
covered whole draws nothing, so records nothing; its `vis` lines say when.

## The AppKit reference

`tests/bench/appkit/` holds the tools, run in the macOS test virtual machine:

- `akref.swift`: a plain `NSScrollView` with the overlay scroller, recording every scroll event
  it receives and, at every display-link frame where something changed, its offset and scroller.
- `gplay.swift`: posts a scripted gesture through the system (CGEvent at the HID tap), with
  scroll and momentum phases.
- `gestures.py`: the acceptance gestures, as gplay files.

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

| Fixture | Resting place, ours / AppKit | Deepest stretch, ours / AppKit | Worst frame after lift, ours / AppKit |
|---|---|---|---|
| slow-drag | 300 / 300 | none | none (no glide) |
| fast-drag | 600 / 600 | none | none |
| tiny (sub-point and start-threshold moves) | 208 / 208 | none | none |
| drag-past-top (240 pt pull, held, released) | 0 / 0 | -17.8 / -17 | -14.59 / -15 |
| regrab-bounce (pull, release, grab again during the return) | 0 / 0 | -9.18 / -9 | -6.65 / -7 |
| wheel-5 (five mouse-wheel notches, no smooth scrolling) | 250 / 250 | none | every frame within half a point (10 pt a notch, at once; the renderer's default, 40 pt eased over 200 ms, reached 383) |
| glide-into-top (the platform's glide with our edges: momentum reaching the top at about 1000 pt/s) | 0 / 0 | -8.8 / -8 | -3.45 / -2 (the first frame past the top), every frame from the crossing within half a point |

The wheel row holds on macOS only. There each scroll event carries the system's line count
(`scrollingDeltaY`), already scaled by its wheel acceleration, and AppKit scrolls 10 points a
line at once; our own scrolling does the same there. Elsewhere a notch arrives as one line with
no acceleration, so 10 points would crawl: the renderer's own wheel stays (120 points a line on
Linux, eased) until the wheel is designed with our compositor. The fixture's notches were posted
as one line each, 60 ms apart; what a real mouse delivers (fractional and accelerated line
counts) is not measured yet.

A diagonal fixture (more horizontal than vertical over a vertical-only list) is not kept yet.
AppKit locks the gesture to its dominant axis, so the list does not move; ours moved it 120 pt.
The fix is a renderer change (a scroll physics option that leaves a vertical-only list still
under a mostly horizontal trackpad gesture). The fixture joins the check when that change is
pinned.

## Acceptance run: whole gestures, live

The same gestures posted through the system to AppKit's `NSScrollView` and to our window
(`tests/bench/scrollref`, 300 rows of 28 pt, the renderer with the diagonal change), in the
macOS test virtual machine at 60 Hz, scale 1. "Ours" uses our physics and drops the system's
momentum; "platform" follows the system's momentum (the renderer's own default on macOS).
Frame by frame, a live run differs more than a replay: the system coalesces events differently
for each window, so the per-frame columns below take out AppKit's drawing lag (the best shift
of 0 to 50 ms) and round ours to whole points as AppKit draws. Latency is from an event's
system timestamp to the first frame drawn after it (AppKit: the frame whose display-link time
follows it).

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

## The platform's glide with our edges

A third trackpad mode, for comparison and not the default: `request({op: "scrolling", mode:
"system-glide"})` (the others are `"own"` and `"platform"`), the middle list of the canvas entry
"Scrolling: compare". The fingers drag and stretch as in ours. Once they lift in bounds, the
system's momentum events move the list point for point (on macOS; elsewhere none arrive, so
nothing glides). Where that glide would cross an end it stops there and leaves at the
momentum's own speed (over its last two events), so the stretch and return are ours; the rest
of that momentum is ignored. Momentum after fingers lift past an end is ignored too: our return
runs from there. In the renderer this is `ScrollPhysics::system_momentum` with its own trackpad
scrolling on.

The stretch where a glide crosses an end is `carry v t e^(-rate t)`; AppKit's glide reaching its
top at about 1000 pt/s stretches 8 whole points, which fits a carry of 0.26 to 0.29 at our
return rate (we use 0.27; WebKit's published 0.31 stretched 10). It applies to our own glide too.
Replay fixtures: `glide-into-top` (AppKit's events, the top placed where their momentum arrives at
AppKit's arrival speed, compared from each side's crossing) and `glide-to-top` (the same events
started where their momentum ends exactly at the top: no stretch, at rest there).

The same gestures live, in the macOS test virtual machine (60 Hz, scale 1, load 1.7 to 3.4),
against an `NSScrollView` fed the same events:

| Gesture | Resting place, ours / AppKit | Glide after lift, ours / AppKit | Stretch, ours / AppKit | Latency, ours / AppKit | Frames drawn / due while moving |
|---|---|---|---|---|---|
| slow drag | 300 / 300 | none | none | 4 / 22 ms | 119 / 121 |
| fast drag | 600 / 600 | none | none | 12 / 21 ms | 25 / 25 |
| tiny moves | 208 / 208 | none | none | 13 / 32 ms | 5 / 5 |
| drag past top, release | 0 / 0 | 16 / 15 pt, 0.47 / 0.29 s | -17.8 / -17 | 3 / 86 ms | 90 / 107 (held still for 0.3 s) |
| release during bounce-back, grab again | 0 / 0 | 5.9 / 5.2 pt | -9.2 / -8 | 10 / 87 ms | 76 / 95 (held) |
| flick and glide | 813 / 1154 | 690 pt in 1.38 s / 1051 pt in 0.88 s | none | 12 / 32 ms | 80 / 88 |
| fast flick | 1114 / 1341 | 995 pt in 1.52 s / 1293 pt in 0.93 s | none | 4 / 20 ms | 93 / 94 |
| the same flick with room to glide | 1962 / 1435 | 850 pt in 1.46 s / 1398 pt in 0.95 s | none | 4 / 32 ms | 77 / 94 |
| flick into the top (from 1500) | 462 / 24 | 811 / 1307 pt | none / none (AppKit stopped 24 pt short this time; in the run above it reached the top with 8) | 8 / 30 ms | 91 / 94 |
| the same flick from 900: its momentum reaches the top | 0 / 0 | 685 / 747 pt | -4.4 / -52 (ours arrives at the end of the sent momentum, AppKit at full glide); ours at rest 0.6 s after the crossing and still while the system's momentum went on to 0.9 s after it | 8 / 22 ms | 75 / 77 |
| second flick during a glide | 1343 / 1686 | 652 / 996 pt | none | 3 / 28 ms | 109 / 114 |
| touch that stops a glide | 530 / 863 | 370 pt, stopped by the touch / 759 pt, stopped | none | 5 / 32 ms | 22 / 23 |
| diagonal over a vertical list | 200 / 200 (neither moves; a later run, with the diagonal change in the renderer) | none | none | | |
| horizontal list | 400 / 400 | none | none | 4 / 36 ms | 31 / 31 |
| nested: inner horizontal list | 200 / 200 | none | none | 4 / 19 ms | 21 / 21 |
| nested: vertical drag over the inner list | 300 / 0 | none | none | 7 ms / no movement | 31 / 31 |
| wheel, one and five notches | 210 / 210, 250 / 250 | at once / at once | none | 4 / 29 ms | |

- **Glides are the system's**, the momentum it sends, to the point: so in the virtual machine,
  where momentum is scripted, they are as short as the platform mode's, and AppKit glides 1.5
  times farther than the momentum it is sent. Which of the three matches AppKit under a real
  trackpad is for the owner's recordings and hands.
- **Ends:** the glide stops at an end and turns into our stretch and return; no momentum is
  replayed after the return (the replay fixtures above, and the scroll-record check flings each
  of the three lists).
- **Everything else is ours:** drags, the stretch under the fingers, the return, wheel and axes
  match as in the run above.

## As a native Mac list

A candidate, not the default: `request({op: "scrolling", mode: "mac-list"})`, list D of the
canvas entry "Scrolling: compare" ("Ours, with the glide, stretch and return of a native Mac
list"), or `KIT_SCROLL_PHYSICS=mac-list` for a whole window. It is our own scrolling (the
system's momentum events are dropped, as in A) with the physics an `NSScrollView` draws by
itself, from kit/docs/macos-scrolling-values.md: the renderer's `ScrollPhysics::APPKIT_NATIVE`,
core `ScrollPhysics::MacList`.

- **Glide:** a cubic ease-out, `v(t) = v0 (1 - t/T)^3` with `T = 0.063 v0^(1/3)` seconds,
  covering `v0 T / 4`: 0.63 s and 158 pt at 1000 pt/s, 0.91 s and 682 pt at 3000. A step needs
  only the current speed (the cube root of the speed falls by 1/0.063 per second), so it is
  exact at any frame rate, and a snap point's projection uses the same curve. Our default glide
  is an exponential (classic: 4.0 per second).
- **Launch:** an exponential average of the finger's speed over its movements, each movement's
  distance over the time since the one before, the newest weighted 0.8; movements under 2 ms
  apart are counted with the next, a pause over 0.2 s starts over; at most 20,000 pt/s (ours:
  the least-squares slope of the last 60 ms, at most 8,000 pt/s).
- **Stretch under the fingers:** `c x / (1 + c x / H)` with c 0.075 and H the list's own visible
  length on that axis, so a short list stretches less (600 pt: 17 for 240 pt of pull, 33 for
  480, 89 for 1400; 300 pt: 77; 900 pt: 94 for 1400). AppKit floors what it draws to whole
  points; we do not, the drawn offset is ours to snap.
- **Return:** `(s0 + 0.31 u t) e^(-12.5 t)`, as AppKit's; from a still hold, `s0 e^(-12.5 t)`. A
  glide that reaches an end starts that return from the edge with its speed there: deepest
  `0.31 u / (12.5 e) = 0.00912 u`.

**Confidence.** The glide's shape, the stretch and the return were read from AppKit and checked
live (the values document). The launch is the weakest number, medium-low confidence: it is the
documented average, but AppKit's own timestamps could not be observed, and recomputing that
average from scripted events gave 0.6 to 1.0 times the launch AppKit drew (median 0.87). On the
owner's 163 recorded flicks this mode glides 0.28 to 0.77 times as far as the system's glide
events carry lists B and C (farther apart for slow flicks), which is what a native list does
too, since it ignores those events' length. What would settle it: one session on a Mac with a
real trackpad, recording, for the same flicks, the finger events with their timestamps and the
offsets an `NSScrollView` draws (the recorder, `KIT_SCROLL_RECORD`, with a native list beside
ours), then fitting the launch factor on those pairs.

**Checks.** `--only mac-list` (tests/lib/mac_list.py): headless, through scroll_trace with
`SCROLL_PHYSICS=mac-list` at 1000 frames a second, against the formulas: 15 flicks from that
recording (300 to 11,000 pt/s) and one past the speed limit, every frame within half a point
of the cubic from the launch the average gives for the same events, and at rest within half a
point of `v0 T / 4`; held pulls at 300, 600 and 900 pt within 0.05 pt of the stretch and flooring
to AppKit's values; returns from 17.5 and 34 pt within half a point; a glide into the top whose
stretch peaks at `0.00912 u`. Drawn, on Linux (`scroll.mac-list.drawn`): list D under compositor
input, its pull against list A's for the same swipe (within 10%), and a flick's drawn path
against the cubic (within 3% rms of its distance; the path is read through the inspect tree
every 50 to 100 ms).

Results (Linux build machine, renderer commit with `APPKIT_NATIVE`): all 16 flicks within
0.02 pt at every frame and at rest; the pulls equal the formula (17.48, 33.96, 89.36, 77.78,
94.03, flooring to AppKit's 17, 33, 89, 77, 94); the returns within 0.08 pt; the glide into the
top at 3000 pt/s arriving at 2455 pt/s, stretched 22.39 pt against 22.39; drawn, list D pulled
63.9 to 64.2 pt where the formula gives the same for list A's 60.1, and glides of 90 to 383 pt
fitting the cubic within 0.6 to 2.7 pt rms (six runs; the fitted start may fall after the
lift, which still tests the shape, as any later part of this glide is the same curve from a
lower speed; one earlier run read no glide at all, before the check retried a flick that ran
into the end, and was not explained).

**Open: the finger deltas on Linux.** On macOS the deltas we receive already carry the system's
scroll acceleration, and the launch above is fitted to such deltas; on Linux libinput passes
touchpad scrolling without acceleration, so the same hand would launch shorter glides. Three
ways: accept the raw deltas (glides shorter than on a Mac for the same hand); give our compositor
an acceleration curve for touchpad scrolling (a starting point is the open-source macOS HID
event system's scroll acceleration tables); or add a gain to the launch in the physics. This is
the owner's to decide; nothing here implements any of them.

## The glide after a flick

Measured on the owner's recordings of a real trackpad (2026-12-16; 842 flicks across six
recordings, 48 in the evening one whose momentum macOS ran to its end). For each flick, the
speed macOS's momentum starts at (the largest of its first three events, over their interval)
against the finger events of the same gesture:

- **macOS starts its glide well above what the finger events show:** about 1.6 times the
  fastest finger event (1.47 to 1.91 in most flicks), about 1.75 times an average of the last
  two or three. The fingers are still speeding up when they lift, but macOS does not extrapolate
  that (a fit with the last change of speed gives it a negative weight): it is a gain. The
  finger events come 60 a second; the system sees the touches more often, and no average of the
  events predicts its start better than a quarter either way per flick (least squares over 18 to
  60 ms, or a weighted average with weights 0.5 to 1: p10 to p90 always about 0.7 to 1.3 of
  macOS's). So the start can be right on the median, not flick by flick.
- **Ours started at a third to a half of it.** The release was the least-squares slope of the
  finger's travel over its last 60 ms: on a finger that speeds up through a quick flick (four to
  seven events), that is about its mean speed over the window, roughly half the last event's,
  with no gain on top; and it was capped at 8,000 points per second where macOS reached 12,900.
  Replayed through our physics, the evening's flicks started at a median 0.53 of macOS's
  speed and glided 0.48 of its distance (read from the live list's drawn frames, a median of
  0.33). Nothing between the estimate and the glide lost speed: the drawn glide ran at
  about 0.9 of the estimate, as the first frames of decay take.
- **The fix:** the release is an average of each movement's speed, the newest weighted 0.8,
  times 1.9, up to 20,000 points per second (`platform.rs`, `CLASSIC_RELEASE_*`; the renderer's
  `ScrollPhysics::release_gain`). Replayed, the evening's flicks start at a median 1.06 of
  macOS's speed (p10 0.73, p90 1.49), glide 0.95 of its distance (0.69 to 1.61), slow under 2
  points a frame at 1.16 of its time (1.01 to 1.37), and run at 0.82 of its speed a quarter of
  a second in. The earlier recordings give starts of 1.09 to 1.29 and distances of 0.94 to 1.21.
- **The shape that remains:** macOS holds its speed for about 0.1 s, then slows at about 5 per
  second; ours slows at 4 per second from the start (the renderer's glide is a function of the
  speed alone, so it cannot hold). Ours is therefore a little slower in the first quarter of a
  second and a little longer at the end. A glide that holds would need the renderer to keep the
  time since the lift in every place it steps a glide (the scroll, the painted pose, snapping).
- **On a Mac, the system's first momentum event** could seed our glide exactly (the decay and
  the bounce staying ours): that is the third list's mode with our decay instead of the
  system's. Not built: the fitted release brings the median to macOS's, and on our own OS the
  input is libinput's, where the estimate is the only source.

The `scroll.replay.owner-flicks` check (tests/data/scroll/owner-flicks.json, made with
tests/bench/scroll_flicks.py from the recording: numbers only) replays those 48 flicks and holds
the medians: start 0.85 to 1.25 of macOS's, distance 0.8 to 1.25, time 0.85 to 1.3, speed at
0.25 s 0.7 to 1.2, and no more than a tenth of the flicks starting under 0.6. With the old
release it fails (start 0.53, 33 flicks under 0.6); with the new one it passes (start 1.06, 2
under 0.6).

One flick in the evening's list we manage (about 267 s into the recording) did not move at all:
no list moved during its finger events either (198 points of travel), and the window switched
to the next list's mode 0.35 s later. The pointer was not over a list when it was made; replayed,
it glides as the others.

## The overlay scroll bar

Every scrolling element draws an overlay scroll bar: a scroll area on either axis, a virtual
list and a template list. An element turns its bar off with `scrollBar={false}` (the core's
`no_scroll_bar`). Its size, timing and colours are the `--scroll-bar-*` tokens of
`design/theme.css`, which the core reads (`theme::scroll_bar`) as it reads the caret's. The
backend draws it with the renderer's scroll bar component set to those tokens
(`crates/backend-rune/src/scroll_bar.rs`). The component's gap from the edge, an overlay shown
whatever the system's preference, the pointer anywhere over the strip holding and widening the
bar, the widening's speed, the track painted as a pill under the thumb, the three holds (after a
scroll, counted from the fingers lifting; after a glide; after the pointer leaves), AppKit's page
the thumb in whole points and its shrinking past an end are opt-in settings of the renderer that were added for this. The canvas entry
"Scrolling / Scroll bar" shows it, and the three lists of "Scrolling: compare" have it. The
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
| After a flick | the fade starts 0.7 s after our glide stops (0.63 to 0.66 s on Linux) | 0.70 s after the content stops; AppKit's glide stops a second sooner in this flick (1.05 s against our 2.01 s), so its bar goes sooner: the glide's length, not the bar |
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
(`packages/style/README.md`). The room is beyond the bar's own 3 points. The knob runs, is sized
(the floor rule, on the shorter track) and shrinks past an end between the insets; the track and
the hover pill are inset with it; a click on the track still pages by the list's height (the
content still scrolls under a bar laid over it). The renderer's opt-in `track_ends` carries it.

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
Ours: an end's room is the larger of its inset and the corner's clearance, as AppKit's bar over
the bottom shows.

**The corner's clearance.** A scrolling element whose own corners are rounded keeps its knob
clear of them without being told, at the ends on the bar's side (top right and bottom right for
the vertical bar, bottom left and bottom right for the horizontal one): `max(0, r − 5.5 − 3)`
points of room for a corner of radius `r`, so the knob's tip is `max(3, r − 5.5)` from the end.
The derivation: AppKit's knob (6 points wide, 3 from the side) stops 10.5 points from the end at
the window's 16 point continuous corner, which leaves 2.6 points between the knob's cap and the
curve, measured along the curve's normal. Keeping that gap for other radii (the renderer's
continuous corner, a superellipse 1.25 r long of exponent 2√2, and a circular one) gives tips of
5.1, 6.8, 10.5, 14.3 and 18.3 points for continuous corners of 10, 12, 16, 20 and 24, and
5.3, 6.9, 10.3, 13.8 and 17.4 for circular ones: `r − 5.5` is within half a point of both from
10 to 24 points, a little generous for circular ones, and 0 under 8.5. Only the one radius of
AppKit's could be measured (every window has 16), so the gap is a choice fitted to that sample.
Corners drawn by a frame around the element are not its own: set the inset for those (the
canvas's stage sets `scroll-bar-inset-b-[7.5px]` for the window's corner, the sidebar
`scroll-bar-inset-y-[1.5px]` for its 10 point list). To turn the automatic clearance off, an app
writes `scroll-bar-corners-none` on the scrolling element: then only the insets it writes count
(`scroll-bar-corners-none scroll-bar-inset-y-0` puts the knob 3 points from both ends of a
rounded list).

The check `scroll-bar.inset.*` (entry "Scrolling / Scroll bar: insets"): on a list with 20 point
continuous corners and one under a 44 point bar, the knob stays between the insets near the top,
at the end, dragged up past the top, and stretched past either end, where it is held against the
inset end.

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
- With the platform's glide (compare mode B) the finger part is ours anyway, so it bounces the
  same; mode C ("all macOS") has no stretch at all.
- A list's insets (`scroll-bar-inset-*`) still hold for the bar where there is one.
- The virtual lists take it too, written on the list (`<TemplateList className="... bounce-always-y">`);
  List, Table and Sidebar take a `bounce` prop that puts it on their rows (off by default).
- AppKit: an `NSScrollView` whose content fits stretches under a two-finger drag by default.
  Its `verticalScrollElasticity` is `automatic` unless set, and that behaves as `allowed`; only
  `none` stops it. In the test VM, a five-row list in a 600-point view, pulled 150 points,
  stretched 12 points down and 15 up with `automatic`, 11 and 15 with `allowed`, and not at
  all with `none`.

The check `bounce.always` (entry "Scrolling / Bounce when it fits"): two fingers drag 80 points
over a five-row list with `bounce-always-y`, the same list without it, and a 100 row list at its
top, down and then up. The first stretches as far as the long list at its top, within 15%, both
ways, shows no bar and comes back to rest; the second never moves. `bounce.always.lists` does
the same on "Bounce when it fits: lists": a five-row List with `bounce` and a five-row template
list with `bounce-always-y`, each beside the same list without it.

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
  fixtures is scripted. AppKit follows scripted momentum and then adds a glide of its own; the
  deceleration (4.0 per second) is fitted to that, not to the system's own. It waits for the
  owner's recordings.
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
