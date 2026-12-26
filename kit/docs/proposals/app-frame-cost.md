# What an app's own frame costs, and what to cut

Task T1568, step 1: measured and ranked. The first cut below, telling the desktop only what
changed, is made (the renderer's pin q). The others are proposals. The measuring changed nothing in
the framework but the `KIT_TRACE` recording, which is off unless asked for: its `trace-batch` line now
also carries `at`, `encodeMs`, `applyMs` and `bytes`.

The budget it is read against: at 120 frames a second there are 8.3 ms, the desktop keeps 4.2 of
them, so an app has about 4 ms, processor and card together, in 99 frames of 100.

## How it was measured

`kit/tests/bench/app_frame.sh` runs one app through every case and prints one table a case. Each
case is in a headless compositor of its own, at scale 2, at 1200x800, 2560x1600 and 5120x2880
pixels, with React's production build. The steps come from the renderer's own frame log, which only
a module built with `frame-profile` writes.

```sh
# In kit/ of a checkout, on Linux: the module, then the pack.
KIT_ADDON_FEATURES=frame-profile crates/node-host/build-addon.sh
tests/bench/app_frame.sh --pack app-frame.tar target/addon/kit_node_host.node

# On the machine (it uses the machine's rouge-compositor and card).
tar -xf app-frame.tar && ./app-frame/run.sh            # the cases that move by themselves
tar -xf app-frame.tar && ./app-frame/run.sh --input    # also resize and a React list, with input
```

All input is the headless compositor's test input, so none reaches the session beside it. The table
is also written to `app-frame/out/app-frame.txt`, and ends with `PASS` or `FAIL`. Its header says
what drew, and each case says why frames were drawn whole.

**The figures below are a hosted runner's, and it has no card.** It draws in software, so its card
times and its waits for a buffer say nothing about a real machine. Counts and the processor's steps
do. It also picks the renderer's policy for slow shared-memory cards, which is not what most
machines pick (see 3 below). One run, three rounds of each case, 36 cases, none failed.

## The cases

| Case | What moves |
| --- | --- |
| mover | one small square turns; the renderer animates it, React does nothing |
| sidebar | a 200-point sidebar slides in and out twice a second |
| patch-10 to patch-70 | a block of 10, 30, 50 or 70 % of the window changes color every frame |
| unseen | every frame changes only an element's accessible name |
| flick | a list of 10,000 rows is scrolled (the renderer's own list, and `VirtualList` with input) |
| typing | characters typed into a field |
| video | a 1280x720 picture replaced every frame |
| resize | the window made larger and smaller by its corner |

## What was counted

Counted before the first cut was made: what the desktop was told then is in the third and last points.

- **The window's size does not change the processor's usual work.** The same tree (about 96 nodes)
  takes the same React, apply, commit and layout time at all three sizes. A list shows more rows in a
  larger window (110, 206, 317 nodes).
- **A frame's own processor time is 0.2 to 1.4 ms in the middle** in every case. The tail is where
  the budget is lost (see 4 to 6).
  The slowest hundredth below is the sum of a frame's steps without its waits for a buffer.
- **A small change from React is cheap**: about 0.5 ms in React, 0.05 ms to apply, 0.6 ms in the
  renderer, in the middle. About 129 bytes, 3 operations, 2 views run, 2 elements built by the view.
- **Done again although unchanged**: every frame's list holds every shape of the window (380 to
  1,700), whatever changed. How many of them are sent to the card anew is not counted. A keystroke
  runs 2 views, which build 8 elements. A list's rows are built while the frame is laid out, and
  that count does not include them. Layout nodes measured are not counted at all: the renderer's
  frame log has no such number. A counter in its layout pass, written beside `nodes`, would give it.
- **A part that changes is drawn as that part.** The 10, 30, 50 and 70 % blocks draw that share
  (at 5120x2880 the middle is 10, 31, 52 and 72 %). The two first frames of each round are whole.
- **The desktop is told which part changed**, and it is the part that was drawn (10 % drawn, 11 to
  13 % told). Where a frame is drawn whole, the desktop is told the whole window, although what
  changed may be small (see 1).

## What to cut, in the order of what it saves

"Counted" is from the run above. "Read" is from the renderer's source at our pin, and not measured.
"January" is the planned move of the renderer (`../renderer-upstream/2026-12-24.md`).

### 1. Done: a frame drawn whole is not told whole

- A window that the card draws on Wayland compares each frame's shapes with the last one shown, each
  shape where its scroll or loop puts it, and tells the desktop what differs, as panels and popups
  did already. Frames are still drawn whole, and no picture is kept.
- A frame is still told whole when that cannot be said: a window with a surface of its own, an
  effect over a layer, a window drawn see-through as one, a change of size, and the frame after one
  that did not reach the desktop.
- Counted, on a hosted runner: a frame that changes nothing tells one pixel, typing 0 to 3 % of the
  window, a flick by the wheel 21 % at 1200x800 and 5 % at 5120x2880.
- It costs a comparison a frame, on the drawing thread: at most about 0.4 ms in the middle and
  0.55 ms in the slowest frame in 100, for a flick in the largest window (about 2,000 shapes).
- The `told` part of the behaviour check holds it (`packages/components/test/told.mjs`): the screen
  after each step is the one told whole. It does not see a picture replaced in the renderer's cache
  under the same id, or a lost frame.
- January: upstream's head (`fe9b5cfd5`, 2026-12-23) does this for desktop surfaces only, so the
  move has to carry it.

### 2. A frame that changes nothing is drawn whole

- **Counted.** `unseen`: every frame draws 100 % of the window, with the reason `synthetic cold`.
  Since cut 1 the desktop is told one pixel.
- Why (read): the renderer keeps a picture of the last frame to draw over. A frame with nothing to
  draw never makes one, so while none exists each such frame is drawn whole. An app that has had a
  visible partial change holds one, until whole frames make the renderer let it go.
- Saves: the app's own card time for the window, for every such frame.
- Where: the renderer's. January: the rule is the same at upstream's head.

### 3. A small change is drawn whole on some kinds of card

- **Read, not measured.** The renderer chooses a policy by the kind of card:
  - a card with its own memory: no picture is kept, every frame is drawn whole and told whole;
  - a tile-based mobile chip: a window over 32 MiB (5120x2880 is 56 MiB) is always whole, and one
    over 8 MiB (2560x1600 is 16 MiB) is partial only after eight frames each under 20 % of it;
  - on macOS, the branch built for it: over 8 MiB always whole, unless a window asks otherwise,
    which our windows do not;
  - others: partial up to a share of the window (60 %, or 88 % on the slow shared-memory cards).
- Saves beyond 1: for typing or a caret in a large window, nearly all of the app's card work, where
  this applies, at the price of a kept picture.
- Where: the renderer's policy. On macOS it is one setting of ours. January: cards with their own
  memory still keep no picture at upstream's head; the other branches were not compared.
- To check first, on real machines: the table's "whole in N frames" reasons (`discrete gpu`,
  `mobile tbdr size`, `mobile tbdr area`), and the card's time.
- The policy's name is not reachable from an app. Only those reasons show it.

### 4. New rows in a flicked list

- **Counted.** The slowest hundredth of frames takes 6 to 10 ms of processor time with the
  renderer's own list, against 1.1 ms on average; at 1200x800 nearly all of it is commit, layout and
  text. With `VirtualList` it is 10 ms at 1200x800, 15 at 2560x1600, and 34 in the one slowest frame
  at 5120x2880, mostly commit and view. That is up to 8 times the budget.
- With `VirtualList`, the way from the list's report to React's batch also takes 6.5 to 9 ms in the
  middle, waits included. React already renders ahead of what is shown: 2.5 viewports behind, 3
  ahead, and what 250 ms of travel adds, at most 200 rows.
- **Our part.** React's rows, applying their batch (0.2 to 0.4 ms each in this run), and building a
  row's elements when the renderer asks for it, during the frame's layout. Our view function itself
  took 0.13 ms a run, so it is not what the slow view steps are made of. The frame log does not say
  which step the row building falls in, and no count of rows built is kept: **our share of the slow
  frames is not measured.**
- **Made ahead or spread, without the move.** Read: the renderer already mounts rows ahead of the
  view (0.75 viewports either side, 1 ahead in a fast scroll) and spreads them over frames, 1 or 2 a
  frame when nothing is missing, more on a jump. It decides which rows are built; we could widen
  that for our lists (`virtual_overscan`, which we do not set), which makes rows earlier and keeps
  more of them, and does not make one row cheaper. A guess: it would not move the tail much.
- Where: commit, layout and text are the renderer's. January: upstream's new tree goes at exactly
  the commit's cost. **Do not build before the move**; measure again after it.

### 5. A picture that changes every frame is copied

- **Counted.** `video`: the upload step takes 0.8 ms in the middle and 2.2 to 3.5 ms in the slowest
  frame in 100, of 4 ms, for a 1280x720 picture. It grows with the picture, not the window.
- Saves: about 2 to 3 ms in the tail (a guess).
- Where: ours and the renderer's: a way to hand over a picture that the card can read where it is.
  January: not looked at.

### 6. The tail of a sliding sidebar

- **Counted.** The slowest hundredth of frames takes 7 to 10 ms at 1200x800 and 2560x1600, in upload,
  commit and submit. In software, submit holds some of the drawing itself, so this needs a real
  card before anything is built.
- The slide is drawn whole at 1200x800 and 2560x1600 (`most of it changed`, `many changed`: over the
  policy's share of the window, or over 1,024 shapes), and partial at 5120x2880 (57 % in the middle),
  where the same 200 points are a smaller share. A large window does not make this worse.
- Saves: unknown (a guess: most of it on the card, if the sliding part were moved and not redrawn).

### 7. The app's drawing thread may run on a slow core

- **A guess.** The compositor asks for a fast core while it draws (T1513); an app does not ask. On a
  machine with two kinds of core, an app could ask the same, only while it draws a scroll or an
  animation. The table says on which kind of core frames ran, where the machine tells it.

## Not worth cutting

- React, the protocol and apply for a small change: about 0.5 ms together in the middle.
- An animation the renderer runs itself (`mover`): 0.2 ms of processor time, 1 % of the window.
- Typing: 0.6 ms of processor time, up to 6 % of the window.
- Resize: every frame is whole, as a new size has to be. About 1 ms of processor time.

## Not measured

- No card's time (the runner has none; on a real machine the table reads it from the kernel's
  per-process record where the driver writes one, and says "not told" where not).
- Nothing on macOS.
- The script does not run inside a running session: a headless compositor beside it draws on the
  same card, without the session's screen and its refresh rate (the headless one runs at 60 Hz).
- Layout nodes measured, and shapes sent to the card anew.
