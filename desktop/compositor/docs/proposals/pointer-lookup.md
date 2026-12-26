# What is under the pointer: what a lookup costs, and two changes

T1039, 2026-12-23. Both changes are built, on T664's branch. The figures below compare that branch without them
("before") and with them.

**In short.** The task blamed the search for each window's place. That holds for many hundreds of windows only. With
up to 100 windows the time went into asking every window in full, also those far from the pointer. So there are two
small changes, one for each cause. The first helps at any number of windows.

## How it was

`window_hit` (`src/decorations.rs`) goes through the windows from the front. For each it found the place, then asked
in turn for its frame, popups, buttons, clip and surfaces, until one had the pointer. Each place was a search through
the library's list (`Space::element_location`), about five times for a window that was passed over.

- A motion makes one lookup. While the pointer is over no client's surface, each frame makes one more, for the cursor.
- The test's own motion command makes one more after the motion. So the figures in T664's page, which count all of
  it and the frames too, are higher than a real motion's.

## The figures

One lookup with the pointer over the desktop, in µs (every window is passed over), and a frame's whole time in ms.
Two rounds each, their mean.

| Other windows | Lookup before | With change 1 | With both | A frame before | A frame with both |
| --- | --- | --- | --- | --- | --- |
| 0 | 2.1 | 1.1 | 1.2 | 0.07 | 0.07 |
| 10 | 14 | 4.3 | 5.3 | 0.14 | 0.14 |
| 30 | 38 | 13 | 12 | 0.22 | 0.21 |
| 100 | 145 | 49 | 49 | 0.78 | 0.66 |
| 1,000 | 4,290 | 1,130 | 480 | 14.5 | 7.2 |

With the other painter (gles) the lookups are about the same: at 1,000 windows 4,480 before, 1,190 with change 1 and
510 with both. Its frames at 1,000 windows take 16.6 ms before and 9.2 with both. Below 1,000 they vary too much to compare.

- **With the windows a person has open** a lookup is short. At 30 windows and a mouse that reports 1,000 times a
  second, it was about 4 % of one processor and is 1 % (worked out from the table).
- **With 1,000 windows** a lookup took 4.3 ms, so such a mouse asked for more than one processor has. One program can
  open that many. It is now about half of one.
- **One window alone, with the pointer over it,** costs what it did: 2 to 3 µs, and the rounds differ by as much.
- **The work now grows with the number of windows:** 1,000 take ten times as long as 100. They took thirty times as
  long before.
- **A frame costs more than a lookup** at every number of windows. What is left of it is a task of its own, if it is
  wanted.

**With 1,000 dialogs of one window** (T664's own step, `dialogs_cost`; processor time with its frames):

| | Before | With both |
| --- | --- | --- |
| A motion over the desktop, modal ones | 28 ms | 2.3 ms |
| A press and its release, modal ones | 28 ms | 2.8 ms |
| All of them gone at once | 1,580 ms | 290 ms |
| Shown, when 32 stand above one another | 3,340 ms | 1,180 ms |

Measured on one hosted arm64 machine, three builds in turn (run gh-51449808664; the `checked` profile, 800 by 600).
Hosted machines differ from each other, so only figures of one run are compared.

## Change 1: a window that is not near is passed over

Before a window is asked anything else, its box is compared with the pointer: its surfaces' bounding box, and its frame
with the grips' farthest reach around it. Outside both, the next window is taken.

- The box may be too large, never too small: a window that is near is asked in full, as before.
- **Always asked in full:** a window with a popup (a popup may lie anywhere), and one that is maximized or
  fullscreen.

## Change 2: each window keeps its place

The library gives its windows in order, but not their places with them. It is not patched. So a small type of ours
holds the library's list, and writes a window's place on the window as it is mapped, moved or unmapped.

- `element_location` then reads that place. Its callers stay as they are, the frame's among them.
- The library's list can be changed only through this type. The compiler refuses anything else, so the two
  places cannot part by a forgotten call. The type is `PlacedWindows`, in `src/placed.rs`.
- A window whose client is gone loses its place just before the library drops it.

## The tests

- **The step `pointer_lookup`** of the headless check asks for a grid of points over the output what is found with and
  without change 1, and compares each kept place with the library's. It does so after each of these:
  - a window moved, also while it is dragged, resized from three sides, and brought forward;
  - a popup outside its window, and one gone; maximized, fullscreen, and back; a small buffer in fullscreen;
  - a change of scale; a window held by its dialog, moved with it; the widest grips;
  - unmapped, mapped again, not answering, its client killed.
- It uses windows with our frame, with a declared shape and controls, and with a surface outside their geometry. On a
  small output it asks at every point.
- **Twelve faults were put in on purpose**, one at a time: the frame's bar, the grips, popups, modes, surfaces or the
  geometry left out of the box, the box never used, and a place not kept as a window is mapped, moved, unmapped or gone.
  The step catches eleven (runs gh-51452251043 and gh-51454901465).
  - It does not catch the place left on a window whose client is gone. The library has dropped that window, so the step
    can no longer ask for it. That this place is cleared is read in the code only.
- **Twenty-one other steps** were run once with an assertion at each turn of the loop that every kept place is the
  library's: dialogs, activation, modes, scale, shapes, grips, popups and crowds among them (run gh-51449818457). The
  assertion is not in the code.

## Not known

- x86_64 was not measured, and neither was a real mouse on a real screen.
- The step runs with one painter: nothing it asks depends on the painter.
