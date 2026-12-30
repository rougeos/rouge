# A dragged window resists where it lines up

Design for task T451. The owner, 2026-12-21, after using the desktop on the laptop:

> New compositor task: Let's have a little bit of magnetic snapping for windows against other
> windows, borders. Like what macOS. Magnetic is the wrong word, more like a little resistance when
> it's aligned with something. Do some research first.

So this is not a pull toward an edge from a distance, and not tiling. While a window is dragged,
when one of its edges comes into line with something, the window holds there for a little of the
pointer's further travel, then lets go.

**Status: decided and built, 2026-12-23.** The owner answered the four questions of section 8
("as macOS does, as measured"), with resizing in the same change, not as a second step. The cases
the study left open were settled with the kit coordinator (section 9, coordinator-reviewed). The
rule is in `src/align.rs`; the README's "Moving and resizing a window" says how it behaves.

**Clean room.** Everything here comes from public documentation, articles, and behavior observed
from outside: a window's frame read through the public window list while synthetic pointer input
dragged it. No other system's source, private headers or tables were read.

Each claim is marked:
**(P)** primary: the vendor's or project's own documentation;
**(S)** secondary: an article, a review, a forum post by users;
**(M)** measured by us (section 2.2);
**(U)** not verified: an inference or our own choice.

## 1. In short

- macOS has done this since 10.12 Sierra (2016). It is a hold, not a pull. We measured it: the
  window stops when an edge would cross the line, stays for about **33 points** of pointer travel,
  then moves on. It does **not** jump to catch up: the pointer keeps the distance it gained.
- It holds against other windows' facing edges (only where the two overlap on the other axis), and
  against their same-side edges only when the two windows already touch. It also holds against the
  screen's sides and the Dock. A window covered by another does not count. A fast drag passes, and
  so does a drag with Option held.
- The proposal is to take that rule almost as it is, as one pure function in the move grab, with
  three settings that can be changed on a running session: the hold (32 points), the speed that
  passes (250 points a second), and the gap between two windows that meet (proposed 0; decided 1,
  as macOS: section 9).
- Resizing by an edge or a corner gets the same hold, in the same change (the owner's answer).

## 2. What macOS does

### 2.1 From reading

- Apple's own help: "Drag a window close to another one—as the window nears the other one, it
  aligns without overlapping." And for resizing: "drag the edge you want to resize—as it nears the
  edge of the adjacent window, it aligns with the edge and stops." **(P)** Apple, Mac User Guide,
  "Move and arrange app windows on Mac", read in its macOS 10.13 and macOS 27 versions: the same
  sentences in both. The page says nothing about distances, speed or keys.
- It came in macOS 10.12 Sierra. Holding Option while dragging lets the window pass. Resizing an
  edge does it too. "If you slow down briefly when the edge of the window you're dragging meets the
  edge of another window", it aligns, "unless you force it past the edge". It works between windows
  of different apps. **(S)** TidBITS, "Align Windows in macOS 10.12 Sierra", 2016-09-30.
- The targets are "edges of other windows, the menu bar, the top of the Dock (if visible), and the
  sides of the screen". It cannot be turned off; Option passes. **(S)** OSXDaily, "Window Snapping
  on Mac: How to Use It", 2016-12-06.
- A dragged window "snaps to the edges of other windows, both horizontally and vertically", and to
  the screen's edges and the Dock; Option disables it. **(S)** MacMost, "18 Mac Window Arrangement
  Tips and Tricks", 2022-02-24.
- Users in 2026 still find no setting for it; one reports it does not happen when dragging quickly,
  and another that it shows only when dragging very slowly. **(S)** TidBITS Talk, "No macOS setting
  to turn off magnetic alignment when moving windows", 2026-05-03 and 04.
- It is called "edge resistance" rather than snapping: the window "will stop moving for a few
  pixels of mouse-movement", then "starts moving again (without jumping)". **(S)** a feature
  request on the OBS Studio forum, 2018-01-04.
- The distance is given only as hearsay: "within 4 or 5 pixels" (an Apple Community post whose
  author says they may be misremembering), "less than 1/4 inch" (TidBITS Talk). **(S)**, weak.

Reading left open: the travel held, the speed that passes, whether same-side edges count, whether
the other window must overlap on the other axis, whether covered windows count, and what happens
after the hold. So we measured.

### 2.2 Measured

On the macOS test virtual machine, with the coordinator's agreement, 2026-12-22: macOS 27.0.1, one
display of 1472 by 920 points at scale 1, a 30-point menu bar, the Dock at the bottom.

How: a small probe of our own showed two or three plain titled windows at known frames. Synthetic
pointer events pressed on the dragged window's title bar and moved it in steps of 1 point (also 2
and 4), one step every 2 to 40 ms. After each step the window's frame was read through the public
window list. About 60 runs. Coordinates are points, with the origin at the top left.

| What | Seen | Runs |
| --- | --- | --- |
| Meeting: my right edge reaches your left edge, the windows overlapping vertically | The window stops with **1 point** between the frames, for **33 to 34 points** of pointer travel, then moves on. Same for my left edge to your right edge, and for bottom to top. | many |
| No pull | A window 3 points from the line stays 3 points from it. A 4-point step that would cross the line is cut at the line. | all |
| After the hold | The window does not catch up. It moves on from the line at the pointer's pace, and the pointer stays 33 points further along the bar for the rest of the drag. | all |
| Released while held | The window stays where it was held. | 1 |
| Meeting, but no overlap on the other axis (one window wholly above the other) | No hold. | 1 |
| Sharing: my left edge in line with your left edge | Holds (33 points, no gap) **only when the windows already touch** on the other axis (my bottom 0 or 1 point from your top). Not at 2 or 5 points apart, not when they overlap by 1 point or more, not 120 points apart. Left to left and right to right alike. | 11 |
| A window wholly behind another | Not held against. | 1 |
| A window whose facing edge is partly covered by another | Not held against. | 1 |
| The screen's left side | Holds at 0 (no gap), 34 points, then the window goes past it, off screen. | 1 |
| The menu bar | A hard stop: the window's top never goes under it. Not a hold. | 1 |
| The Dock's top | Holds (1-point gap, 34 points) where the Dock is drawn; no hold at the same height beside it. So the Dock counts as a window, not as the screen's usable area. | 2 |
| Speed | At 25 to 100 points a second, always the full hold. From 125 to 250 points a second, full in about half the runs, and cut short (6 to 26 points) or none in the others. At 333 points a second, 0 to 3 points in 4 of 6 runs, 18 in the other two. At 500, none. | 33 |
| Option held | No hold. | 1 |
| Resizing the right edge toward another window | The edge stops 1 point short, for 34 points, and then **jumps back under the pointer**. | 1 |

How sure: the hold of about 33 points, the 1-point gap, the absence of catch-up, and the rules on
overlap, sharing and covered windows were the same in every run that tested them. The speed is the
weakest part: synthetic events on a virtual machine arrive with jitter, so the runs between 125 and
250 points a second split. Our reading is that macOS lets go when the pointer's recent speed goes
over something between 150 and 300 points a second, also during the hold **(U)**. A real trackpad
may behave differently, and a display at scale 2 was not tried.

Not measured: reversing the pointer during a hold; a corner (both axes at once); several displays;
windows of two different apps (reading says it works, **(S)** TidBITS 2016); resizing by other
edges.

One slip during the measurement, set right: the run with Option held left the virtual machine's
window server believing Option was still down for three runs (they ended in a tile). An Option
key-up event cleared it, and a plain drag behaved as before. Those three runs were done again.

## 3. Other systems

| System | What it does | Pull or hold | Settings |
| --- | --- | --- | --- |
| Windows 10 and 11 | Snap is tiling: drag the pointer to a screen edge or corner and a half or quarter layout is offered, taken on release. Nothing is documented about window edges stopping at other windows. **(P)** Microsoft Support, "Snap your windows". | Neither: a layout on release. | Snap on or off, and whether the pointer must reach the very edge. |
| GNOME (Mutter) | Edge resistance: the window sticks at screen and monitor edges, and at other windows' edges only while Ctrl is held, since Mutter 40 (2021). Before that, users found it sticking "until the cursor moves roughly 20 pixels past the edge", read as lag. **(S)** Ubuntu bug 1727225, 2017 to 2021, and Mutter 40.1's release notes as quoted there. | Hold. | None in the settings. |
| KDE Plasma (KWin) | Snap zones: moved within the zone's distance of a screen edge, another window or the screen's center, the window snaps to that edge, "as if the windows were magnetized". An option makes windows snap to each other only when overlapping. **(P)** KDE, System Settings manual, Window Behavior, Movement. Defaults 10 pixels for screen edges and windows **(S)** (KDE mailing list, 2020). | Pull. | Three distances, and the overlap option. |
| labwc (Wayland, after Openbox) | Resistance for screen edges and other windows' edges: the pointer must move that many pixels past an edge before a move or a resize goes across it; a negative value is a snap (a pull) instead; 0 is off. Default 20 for each. **(P)** labwc-config(5), labwc 0.20.3. Openbox has the same pair, default 10 and 20 **(S)**. | Hold (or pull, by sign). | Two distances. |

What we take: macOS's hold, its rule of which edges count, and its handling after the hold. What
we leave: a pull from a distance (KWin, a negative labwc value), because the owner asked for "a
little resistance when it's aligned", not a magnet; a timed hold (old Metacity), because a hold
measured in time feels like lag (the GNOME bug); tiling, which is another task.

## 4. The proposal: the rule

### 4.1 Which edges

The dragged window's **frame**: for a window with our frame, the bar and the content
(`decorations::frame_rect`); for a window that draws its own frame, its window geometry
(`shape::geometry`). Never its shadow.

Against:

1. **Other windows' frames**: every mapped window on any output except the dragged one, that is not
   fullscreen. A maximized one counts like any other (its edges are the usable area's anyway).
2. **The usable area's edges**: the output less the shell pieces' exclusive zones (the strip, a
   menu bar, a dock, when they exist), as `usable_rect` gives it.
3. **The output's edges**, where they are not the usable area's.

Our shell pieces count only through the usable area, along its whole length. macOS holds at its
Dock only where the Dock is drawn **(M)**; our dock does not exist yet, so we keep the simpler rule
and revisit it when it does.

**Covered windows.** Another window's edge counts only if the part of it alongside the dragged
window is wholly uncovered: no window above it in the stack, the dragged one aside, overlaps that
strip. That matches both measured cases (wholly covered, partly covered: no hold) **(M)**.

### 4.2 Two kinds of lining up

On each axis, for each edge of the dragged window:

- **Meeting**: my right edge against your left edge (and left against right, bottom against top,
  top against bottom). The aligned place leaves `gap` points between the frames. It counts only
  when the two frames overlap on the other axis by at least 1 point.
- **Sharing**: my left edge in line with your left edge (and right with right, top with top, bottom
  with bottom). It counts only when the two windows **touch** on the other axis: the gap between
  my bottom and your top (or my top and your bottom, and so on) is between 0 and `gap + 1` points.
  That is macOS's rule **(M)**: it lines up a stack, not windows far apart.
- **Areas**: each edge of the dragged window against the same edge of the usable area and of the
  output (my left edge at the area's left edge), with no gap, whichever side it comes from.

### 4.3 The hold

The move grab turns the pointer's travel into a wanted place, as now (`initial + delta`). Each axis
then has its own small state: the line it is held on, if any, the travel absorbed so far, and the
`slip` (the travel kept from earlier holds).

1. **No pull.** A window is never moved toward a line. It is stopped only when the step from where
   it is now to the wanted place would make an edge land on or cross a line. It is then put on the
   line, and the travel past the line counts as absorbed.
2. **Held.** While held, travel further in the same direction adds to the absorbed travel; travel
   back takes from it. The window stays on the line until one of the ways out below happens. If the
   travel back brings the absorbed travel below 0, the window leaves the line backward, with no
   jump.
3. **Ways out.** The hold lets go when:
   - the absorbed travel goes over `hold` points (32);
   - the pointer's speed over its last 50 ms is above `pass_speed` (250 points a second), whether
     at the moment the line is met (then there is no hold at all) or during the hold;
   - Option (Alt) is held at that motion. While it is held, nothing holds.
4. **After letting go**, the window moves on from the line at the pointer's pace. It does **not**
   jump to catch up: the absorbed travel goes into `slip`, and the pointer stays that far ahead on
   the bar. That is what macOS does **(M)**, and it is the difference between resistance and a
   snap: a 32-point jump at the moment of letting go would be the snap the owner did not want. No
   animation either way. The slip is bounded so that the press point stays inside the window's
   frame: a hold that would carry it out lets go earlier.
5. **Released while held**: the window stays on the line, as on macOS **(M)**.
6. **A drag that starts on a line** (a window already touching another) does not hold when it moves
   away or across; only arriving at a line holds. After a hold lets go, that line does not hold
   again until the edge has left it and comes back.

**Competing lines on one axis.** If one step would cross several lines, the first one met in the
direction of travel holds. Lines closer than 1 point to each other are one line. After it lets go,
the next one can hold.

**Both axes at once.** The two axes are independent: a window can be held on x and y at the same
time (a corner) and each lets go on its own travel. Speed and Option apply to both.

### 4.4 What is not concerned

- A window moved by a means other than the pointer's move grab. There is no key chord to move a
  window (D202), and a double press on the bar zooms; neither drags.
- Maximized and fullscreen windows: the grab does not move them. A maximized window taken out by a
  drag (`take_out_first`) is `Normal` from its first motion, and holds from then on.
- Popups, layer surfaces and the shell's pieces: they are never moved by this grab.

### 4.5 Several outputs

There is one output today. The rule takes a list of areas, so a second output adds its own usable
area and output edges, and other windows anywhere count. The inner edge where two outputs join
holds too: a window straddling two screens is rarely what a person wants **(U)**.

### 4.6 Resizing by an edge

The same hold for the edge being dragged, against the same lines (meeting, sharing when touching,
the usable area and the output). One difference, as on macOS **(M)**: when it lets go, the edge
comes back under the pointer at once. An edge being resized has to stay under the pointer, or the
resize cursor would point at nothing. The owner asked for it in the same change as moving
(section 8); section 9 has the details settled for it.

## 5. Values

| Setting | Proposed | Why | Marked |
| --- | --- | --- | --- |
| `hold` | 32 points | macOS holds 33 to 34 points of pointer travel. 32 is a round number just under it. | macOS measured; ours |
| `pass_speed` | 250 points a second, over the last 50 ms | macOS always held at 83, mostly at 125 to 250, hardly at 333. 250 sits in the middle of where it starts passing. | range measured; value and the 50 ms ours |
| `gap` | proposed 0 points between two windows that meet; **decided 1** (section 9, item 13) | macOS leaves 1 point. Our frames draw their own line and shadow, so touching frames read as one seam; 1 can be tried. | macOS measured; the proposal's 0 ours |
| Option (Alt) passes | yes | As macOS. | read and measured |

Changed on a running session through the control socket, as the scrolling's values are
(`set_scrolling`), until the Settings app carries them:

- `{"cmd":"alignment"}`: the three values and their defaults.
- `{"cmd":"set_alignment","hold":32,"pass_speed":250,"gap":1}`: any of them set now, the others
  kept; `"default":true` alone for the defaults; `hold` 0 turns it off; out-of-range values
  (`hold` 0 to 200, `pass_speed` 0 to 5000 where 0 means never by speed, `gap` 0 to 4) are refused.
  A drag in progress takes the new values at its next motion.

For the owner to try on the laptop, in this order:

1. `hold` 32, then 16, then 48: how much resistance feels like "a little".
2. `pass_speed` 250, then 400, then 0 (speed never passes): whether a quick throw should pass.
3. `gap` 0 against 1, with two windows side by side.

## 6. Where it goes in the code

A new module, `src/align.rs`, holding the rule as pure functions over rectangles, with no Smithay
state:

```rust
pub struct Align { pub hold: f64, pub pass_speed: f64, pub gap: i32 }      // the settings
pub struct Scene { pub others: Vec<(Rect, bool)>, pub outputs: Vec<(Rect, Rect)> }
                   // others bottom to top, each with whether it gives lines; (output, usable)
pub struct Hold { /* per axis: the line held, the travel absorbed, the slip; the recent motions */ }
pub fn aligned(want: Point, now: Rect, scene: &Scene, s: &Align, st: &mut Hold,
               pointer: Point, time_ms: u32, offset: Point, pass_key: bool) -> Point
pub fn aligned_edges(edges: u32, want: Point, now: Rect, scene: &Scene, s: &Align,
                     st: &mut Hold, pointer: Point, time_ms: u32, pass_key: bool) -> Point
```

For a move, `want` is the frame's place where the pointer's travel would put it, `now` the frame as
it is, and `offset` the press point less the frame's place; the result is the frame's new place.
For a resize, `want` holds the moving edges' coordinates and the result the edges to ask for.

In `MoveGrab::motion` (`src/grabs.rs`), after the first-motion threshold and the take-out, the place
computed from `initial + delta` goes through `aligned` before `mode_reach`. `ResizeGrab::motion`
passes its moving edges through `aligned_edges`, judged on the frame at the size last asked, before
the client's min and max. Each grab gathers the scene once a motion: the other mapped windows'
frames in stacking order (a maximized or fullscreen one covers but gives no lines), `usable_rect`
and `output_rect`. It reads Alt from the keyboard's modifiers and the time from the motion event.
Each grab keeps a `Hold`. The settings live on the compositor's state (`align`) beside `grips`.

Unit tests in `align.rs` (34):

- a window 3 points from a line stays 3 points from it (no pull), and a step that would cross is
  cut at the line;
- meeting stops at the line less `gap` on each of the four edges, holds for `hold` points, then
  lets go with no catching up;
- no hold without overlap on the other axis; sharing only when touching;
- a covered edge does not count; the usable area's and the output's edges hold; an edge where two
  outputs join does not;
- a fast drag and the key pass; speed rising during a hold lets go where it is; a pointer that
  stops on the line and starts again slowly holds, but a window a fast drag left exactly on the
  line goes on freely; a careful first motion onto a line holds; one large jump after a pause
  reads as slow;
- travel back lets go at once and nothing is owed; a drag that starts on a line does not hold;
- a corner holds on both axes, each on its own; one step across two lines holds at the first;
- the slip never leaves the press point more than a hold outside the frame; `hold` 0 changes
  nothing; the speed's measure; the control socket's values;
- a resized edge holds, then comes back under the pointer; each edge and a corner; a resized edge
  travelling back stays on the line until the pointer is back.

The headless check's step `window_align` ([check.md](../check.md)) drives the bar and the frame's edges
with `test_button` and `test_motion`, each with its own `time_us`, so a step's speed is exact on any
machine; each press is confirmed by the first motion it moves. It reads `windows` (and, for a
resize, the size the client was asked) after each step. Its lines: the hold's length within a point
at each of the four meeting edges and at the screen's side; no hold without overlap; same-side
edges only when touching; a covered edge not counted; a fast drag and Alt passing; the window never
moved toward a line nor further than the pointer; the pointer's lead kept after the hold; two holds
in a row never leaving the press point more than `hold` outside the frame; each setting changed on
the running session taking effect at the next drag; a resize by each edge and by one corner; and one
case at scale 2.

## 7. What it costs

- A drag now looks at every other window once a motion: a few dozen rectangles, so nothing
  measurable. The cover test is a rectangle against the windows above, also small.
- The slip means the pointer is no longer where it pressed on the bar after a hold. macOS has the
  same; the bound keeps it on the window.
- A person who never wants it can set `hold` to 0 now, and later in Settings.

## 8. Questions for the owner

1. **How much resistance?** (a) 32 points, about what macOS holds; (b) 16, lighter; (c) 48,
   firmer. Pick: (a), then try the others on the laptop.
2. **After the hold lets go?** (a) the window moves on from where it was held, and the pointer
   stays ahead on the bar, as macOS does; (b) the window jumps back under the pointer at once.
   Pick: (a). (b) is a snap at the moment of letting go.
3. **What it lines up with?** (a) other windows' facing edges, their same-side edges when the two
   windows touch, and the usable area's and the screen's edges, as macOS; (b) also same-side edges
   of windows far apart (more stops, as KWin's zones do); (c) the screen's edges only, as GNOME
   does without a key. Pick: (a).
4. **Resizing by an edge too?** (a) yes, the same hold, as a second step after T448; (b) moving
   only. Pick: (a).

**The owner's answer**, 2026-12-23: "a a a a: as macOS does, as measured", and for the fourth: "Not
as a second step, right for the get go." So: a hold of 32 points; no catch-up after it; macOS's set
of lines; resizing in the same change.

## 9. Settled while building (coordinator-reviewed)

The study left these open. They were proposed while building and accepted by the kit coordinator
on 2026-12-23. Where one changes section 4, this section wins.

1. **Travel back during a move's hold** lets go at once and nothing is owed: the window follows the
   pointer back from the line, and what had been absorbed joins the slip, as after any letting go.
   Coming back to the line is an arrival, and holds again.
2. **Both axes**: each has its own line, absorbed travel and slip, and holds and lets go on its own.
   The speed is the pointer's speed in the plane; Alt applies to both axes. A corner is two holds.
3. **Several outputs**: each output's usable area and edges are lines, but an output's edge is not
   a line along the span where another output joins it (this replaces 4.5's guess). An inner
   usable-area edge (a bar on one output) still counts. There is one output today, so this is
   unit-tested only.
4. **Scale**: everything is in logical points (the hold, the gap, the speed, the places), so scale 2
   and fractional scales change nothing. The check runs one case at scale 2. How many pixels the
   gap is at a fractional scale is `src/meet.rs`'s: as many everywhere (T361).
5. **Touchpad**: the same rule on the pointer's travel after acceleration, with the speed from the
   events' own times. Nothing is specific to a touchpad.
6. **Maximized and fullscreen windows** are never lines (their edges are the area's anyway), but they
   still cover what is behind them. A maximized window taken out by a drag holds from its first
   motion. There is no tiling yet.
7. **A resize and the client's constraints**: the hold works on the size the compositor asks, never
   on the size the client commits, so a client's lag or size increments do not feed back into the
   rule. A client with size increments (a terminal) lands near the line, not on it; this is
   accepted. Where min or max size stops the edge, there is nothing to hold. Released while held,
   the last asked size stays, so the edge stays on the line. Left and top edges are judged at the
   moving edge, the opposite one fixed.
8. **The slip's bound** (a correction to 4.3, item 4): the press point may leave the frame by at
   most `hold` points on each axis. "Inside the frame" would have cut an upward hold to the press
   point's height on the bar (about 14 points). So one hold always holds in full, and holds in a
   row cannot carry the window away from the pointer.
9. **Speed** (changed while building, 2026-12-23): the pointer's speed is the distance from the
   oldest sample in the last 50 ms (or the previous sample, when none is that recent) to the
   current one, over their time apart, in points a second.
   - **The press is the first sample**, when the compositor sees the press (a drag of a frame's bar
     or edge, or the Ctrl+Logo chord). A client's own move or resize request has no press time
     known, and starts with no sample.
   - **The interval is at least 20 ms.** Two samples closer than that count as 20 ms apart. A press
     and a motion in the same instant give a finite speed, never a division by 0. A careful start
     from rest, 2 points in 4 ms, reads as 100 points a second and is held. A throw of 100 points at
     once after the press reads as 5000 and passes.
   - **A sample more than 100 ms old is not used**; the speed is then 0. So a press, a pause, then a
     jump or a slow approach reads as slow and holds: a jump larger than the hold lets go in the same
     motion, with no catch-up. A pointer that arrives slowly, stops on the line and goes on slowly
     is held.
   - **A fast drag that stops exactly on a line, then goes on slowly, is not held** (the kit
     coordinator, 2026-12-23): the window is where the person put it, and holding a pull away from
     there would feel like sticking.

   Why it changed: the first rule had no sample before a drag's first motion, so a jump at once
   after the press read as slow. The hosted check showed it: its one-motion drags (`test_drag`, a
   press and one motion in the same instant) were held and landed 32 points short, in six checks.
   A hand that throws a window right after pressing is fast, so the press became a sample. The
   20 ms floor then keeps a careful first motion from reading as fast; without it, 2 points in 4 ms
   would have read as 500 points a second and passed a line beside the window, which is the case
   most likely to be felt first. The kit coordinator accepted the change, and asked for the floor.
10. **A resized edge travelling back during its hold** lowers what was absorbed, and stays on the
    line until the pointer is back at it, then follows it. It has no slip (it must come back under
    the pointer), so the edge never jumps forward while the pointer goes back.
11. **Unchanged** from section 4: a drag that starts on a line does not hold; the 4-point threshold
    of a move comes first; `gap` applies between windows only, never at an area's edge; a covered
    edge is judged on a 1-point strip inside the other window along the span; the other windows are
    every mapped toplevel but the dragged one, of any client.
12. **The key that passes** is Alt, in Option's place. The compositor binds nothing to Alt alone
    (its chords are Ctrl+Logo and Ctrl+Alt+F1 to F12), so a drag with Alt held collides with none.
    Alt still reaches the focused app as a key, as Option does on macOS.
13. **The gap's default is 1 point** between two windows that meet, and none against the screen's
    and the usable area's edges, as macOS was measured (the coordinator, reading the owner's "as
    macOS does, as measured"). Section 5 had proposed 0. It stays a setting: `gap` 0 makes them
    touch.

## 10. Measured again, and changed (T2751, 2026-12-30)

The owner, trying it on a laptop with a trackpad: "Only works at very slow speed, let's match
macOS." and "Aligns too high with the dock (it should be the actual dock edge, not its shadow)."

macOS 27.0.1 on the test machine (scale 1, 1472 by 920), with posted events at 30, 60 and 120 a
second, one window dragged across another's edge and the screen's:

- It held at up to 250 points a second (mixed at 120 events a second), held or not at 300, and
  passed from 350. A fast drag did not touch the line first.
- It held 31 to 34 points of the pointer's travel. The same from the right as from the left, and at
  the screen's side.
- Changing the events' delta fields (none, a tenth, five times) changed nothing: it goes by where
  the pointer is and when.
- Over the Dock a window lines up 1 to 2 points short of the Dock's drawn top.

So `pass_speed` is 300 (was 250), and the dock's line is its drawn edge. Posted events cannot show
what a real trackpad's acceleration does, on macOS or here: if a comfortable drag on a trackpad
still passes, `pass_speed` is the value to raise.

## Sources

- Apple, Mac User Guide, "Move and arrange app windows on Mac" (macOS 10.13 and 27 versions):
  https://support.apple.com/guide/mac-help/mchlp2469/mac
- TidBITS, "Align Windows in macOS 10.12 Sierra", 2016-09-30:
  https://tidbits.com/2016/09/30/align-windows-in-macos-10-12-sierra/
- OSXDaily, "Window Snapping on Mac: How to Use It", 2016-12-06:
  https://osxdaily.com/2016/12/06/use-window-snapping-mac/
- MacMost, "18 Mac Window Arrangement Tips and Tricks", 2022-02-24:
  https://macmost.com/18-mac-window-arrangement-tips-and-tricks.html
- TidBITS Talk, "No macOS setting to turn off magnetic alignment when moving windows", 2026-05:
  https://talk.tidbits.com/t/no-macos-setting-to-turn-off-magnetic-alignment-when-moving-windows/33394
- OBS Studio forum, "Source snapping: edge resistance the OS X way", 2018-01-04:
  https://obsproject.com/forum/threads/source-snapping-edge-resitance-the-os-x-way.79136/
- Microsoft Support, "Snap your windows":
  https://support.microsoft.com/windows/snap-your-windows-885a9b1e-a983-a3b1-16cd-c531795e6241
- Ubuntu bug 1727225, "Excessive window snapping while dragging, looks glitchy":
  https://bugs.launchpad.net/ubuntu/+source/gnome-shell/+bug/1727225
- KDE, System Settings manual, Window Behavior:
  https://docs.kde.org/stable_kf6/en/kwin/kcontrol/windowbehaviour/index.html
- KDE mailing list, D27164, the Moving options' defaults, 2020-02:
  https://mail.kde.org/pipermail/kwin/2020-February/003267.html
- labwc-config(5), labwc 0.20.3, "Resistance":
  https://manpages.debian.org/unstable/labwc/labwc-config.5.en.html
