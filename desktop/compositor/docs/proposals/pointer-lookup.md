# What is under the pointer: what a lookup costs, and two changes

T1039, 2026-12-23. Measurement and proposal. Nothing is built; it waits for T664, which touches the same code.

**In short.** The task blamed the search for each window's place. That holds for many hundreds of windows only. With
up to 100 windows the time goes into asking every window in full, also those far from the pointer. Two small changes
follow, one for each cause. The first helps at any number of windows.

## How it works today

`window_hit` (`src/decorations.rs`) goes through the windows from the front. For each it finds the place, then asks
in turn for its frame, popups, buttons, clip and surfaces, until one has the pointer. Each place is a search through
the library's list (`Space::element_location`), about five times for a window that is passed over.

- A motion makes one lookup. While the pointer is over no client's surface, each frame makes one more, for the cursor.
- The test's own motion command makes one more after the motion. So the figures in T664's page, which count all of
  it and the frames too, are higher than a real motion's.

## The figures

One lookup with the pointer over the desktop, in µs (every window is passed over). Two rounds each, their mean.
A frame's whole time is beside it, in ms.

| Other windows | Today | 1: far windows passed over | 2: places kept | Both | A frame today | A frame with 2 |
| --- | --- | --- | --- | --- | --- | --- |
| 0 | 2.6 | 1.4 | 2.6 | 1.3 | 0.09 | 0.09 |
| 10 | 15 | 4.3 | 16 | 4.6 | 0.16 | 0.16 |
| 30 | 41 | 11 | 44 | 12 | 0.28 | 0.28 |
| 100 | 153 | 45 | 151 | 43 | 0.80 | 0.77 |
| 1,000 | 4,390 | 1,160 | 1,420 | 410 | 16 | 8.4 |

What one window costs that is passed over, in ns, with the places kept (the clock's own 32 ns taken off):
frame 500, buttons 230, surfaces 180, popups 150, geometry 150, clip 70, offset 20. The look at its box alone, for
change 1, takes 300 to 420.

- **With the windows a person has open** a lookup is short. At 30 windows and a mouse that reports 1,000 times a
  second, it is about 4 % of one processor today and 1 % with change 1 (worked out from the table).
- **With 1,000 windows** a motion takes 4.4 ms, so such a mouse asks for more than one processor has. One program can
  open that many.
- **Dialogs** cost the same: 4,700 µs today with 1,000 modal ones, 520 with both changes.
- **A frame costs more than a lookup** at every number of windows. Change 2 halves it at 1,000. The rest is a task of
  its own, if it is wanted.

Measured on one hosted arm64 machine, one build with switches, so before and after differ in nothing else
(run gh-51441374007; the `checked` profile, pixman, 800 by 600, T664's branch at 5c93ae2e5). An earlier run on a faster
machine had the same proportions (gh-51440349553: 95 µs at 100 windows, 2,500 at 1,000, 950 with change 2).

## Change 1: a window that is not near is passed over

Before a window is asked anything else, its box is compared with the pointer: its surfaces' bounding box, and its frame
with the grips' farthest reach around it. Outside both, the next window is taken.

- The box may be too large, never too small: a window that is near is asked exactly as today.
- **Always asked in full:** a window with a popup (a popup may lie anywhere), and one that is maximized or
  fullscreen.
- In the trial the answer was the same with and without it at 1,120 places over the whole screen, with 30 windows and
  with 30 modal dialogs.

## Change 2: each window keeps its place

The library gives its windows in order, but not their places with them. It is not patched. So a small type of ours
holds the library's list, and writes a window's place on the window as it is mapped, moved or unmapped.

- `element_location` then reads that place. Its callers stay as they are, the frame's among them.
- The library's list can be changed only through this type. The compiler refuses anything else, so the two
  places cannot part by a forgotten call. In the trial nothing else had to change.
- A window whose client is gone loses its place just before the library drops it.
- In the trial both places were compared at each question, while windows opened, were pointed at and were pressed: always the same.

## Order

Change 1 first: it is a few lines in one function and helps at any number. Then change 2, for the many. Both together
meet "in one walk, whatever their number". Without change 2 the work still grows with the square of the number.

## The tests

1. The lookup with and without change 1 gives the same answer over the whole screen, in a test build: windows with our
   frame, with a shape and controls, with neither; with popups outside their window and subsurfaces outside its
   geometry; maximized, fullscreen, cropped; held by a dialog; not answering.
2. The same at each grip's outer edge, one point inside and one outside, with the grips set to their widest.
3. Kept and searched places agree after each of: map, move, resize from the left and top, maximize and back,
   fullscreen and back, a change of scale, unmap, map again, a client that is killed.
4. The figures again, by the same script, with both painters and on both architectures.
5. The check's steps on presses, hovers, frames, popups and held windows, with both painters.

## Not known yet

- Only plain windows with no popup were measured, with one painter on one architecture. The trial moved no window.
- T664 still changes how a held window is found and the first question of a lookup (whether the front window is
  fullscreen). The figures are taken again on what lands.
