---
id: T1061
title: Compositor — a large window's first frame takes 26 to 43 ms to the screen
status: done
owner: t389-perf
area: kit
created: 2026-12-23
updated: 2026-12-24T02:26Z
---

## Goal

Under our compositor, a large app's first frame is reported on the screen 26 to 43 ms after the app sent it. Under sway it is 5 to 6 ms. A small window has 3 ms in both.

Found beside T1045, with a headless compositor that draws with the processor. It may be only the cost of painting a large new window, or it may be a wait.

If it is a wait, every app's window comes that much later than it has to.

## Done when

- [x] Said with the compositor's own times what the 26 to 43 ms are: painting, a wait for the next refresh, or something else, on both architectures
- [x] If it is a wait: repaired, with a check that fails without the repair. If it is painting: what it costs on a machine with a graphics card is on the list for the test PC

## Log

- 2026-12-23T21:33Z started: Started. First the question: is the time between the app's first frame and the screen spent painting, or waiting? One hosted job with the compositor's own times.
- 2026-12-23T21:35Z Read in the compositor: a pass begins as soon as the app's frame is there, unless one was drawn less than a refresh before. The app is told the frame is shown only once the pass is drawn, so the time told holds all of the drawing.
  - A guess, to be measured: Tasks and Files are see-through, and the compositor blurs what is behind them, with the processor here. The template may not be.
  - A hosted job on each architecture starts four windows (the template, the template at the size of Tasks, Tasks, Files), 12 times each with the blur on and off by turns. It splits each start into the wait before the pass, the drawing and the telling.
- 2026-12-23T21:43Z It is drawing, not a wait, on both architectures (gh-51443512850 arm64, gh-51443524284 x86_64). From the app's first frame sent to told shown, median of 12, blur on / blur off:
  - Tasks (1100x720): arm64 31.6 / 3.3 ms, x86_64 51.3 / 4.3;
  - Files (980x600): 24.3 / 3.1 and 42.2 / 4.3;
  - the template, which is not see-through: 2.9 and 3.3 either way, and 4.1 and 4.3 at the size of Tasks.
  - The compositor's pass begins about 1 ms or less after the frame is sent, and the app is told as soon as the pass is drawn. All the rest is the blur of what is behind the window, made by the processor, once, in the window's first pass.
  - Not settled: how much of it the image has. These jobs use the workflow's compositor, which has overflow checks the image's build does not. A second job compares the two builds (gh-51445082416, gh-51445093323).
- 2026-12-23T21:52Z The two builds cost the same: the blur in Tasks takes 26.1 ms in the image's build and 27.4 in the workflow's on arm64 (gh-51445082416), 28.2 and 28.8 on x86_64 (gh-51445093323). Made again in the same window it costs about as much.
  - The x86_64 figure depends on the runner: Tasks takes 34 ms in this job and 51 in the first.
  - On our image this is what a machine without a graphics card has, a virtual machine too: the compositor draws with the processor there. With a card it is not measured.
  - The page is desktop/compositor/docs/proposals/blur-behind.md, section 7, at b4af00d8f on kit/t1061-first-frame-shown (one page, no code).
- 2026-12-23T21:52Z checked: Said with the compositor's own times what the 26 to 43 ms are: painting, a wait for the next refresh, or something else, on both architectures
- 2026-12-23T22:02Z Choice a), a cheaper blur on the processor, looked at first by one hosted job on each architecture: how long each step of the blur takes on Tasks' and Files' own windows, at scale 1 and 2. Its last step row by row runs beside it on the same input and is compared byte for byte. It stops there if that step is not most of the blur.
- 2026-12-23T22:08Z Where the processor's blur spends its time, on the apps' own windows (gh-51448556008 arm64, gh-51448566444 x86_64; 13 blurs of each, a window of 1000x760):
  - The last step, enlarging, is 19.5 of 25.0 ms on arm64 and 26.5 of 35.5 on x86_64. So it is most of the blur, and the work goes on.
  - Made a row at a time, and the first step with it: the whole blur is 10.3 ms on arm64 and 13.2 on x86_64. At scale 2: 97 to 37 ms, and 138 to 49.
  - These totals are counted from the steps, not yet read in a compositor that has the change.
  - The picture is the same to the byte in all 52 blurs on each.
  - Written in the compositor on kit/t1061-blur-rows. A test holds it to the pixel by pixel picture. Its first run is next.
- 2026-12-23T22:20Z The blur by rows works, on both architectures (gh-51449627554 arm64, gh-51449638140 x86_64, at 20472d6c5; before and after by turns, 8 starts of each):
  - One blur of Tasks' window: 26.2 to 6.6 ms on arm64, 37.3 to 8.6 on x86_64. Files: 20.1 to 5.2, and 24.8 to 7.4.
  - The window's first pass, Tasks: 31.4 to 11.8 ms, and 42.4 to 13.7. Files: 24.6 to 9.7, and 29.4 to 12.1.
  - At scale 2 a blur of Tasks' window is 101.6 to 23.8 ms, and 146.1 to 50.5: still more than a frame.
  - The compositor's 279 unit tests pass, and its steps materials, fills and popup_exit with both renderers.
  - The lint refused three lines. Repaired in the head now pushed, whose own job runs on arm64.
- 2026-12-23T22:28Z The blur by rows is ready for the sixth joint tree: e58dac38b of kit/t1061-blur-rows. The coordinator has read it at 4be5cb9f1.
  - gh-51451918753 passed on 4be5cb9f1 (arm64): 279 unit tests, the lint, and the steps materials, fills and popup_exit with both renderers. The new test was seen to fail with each of two faults put in.
  - The head adds two notes to that, on the page and in the README; no job ran on it.
  - The other headless steps have not run with it: the joint tree's desktop run judges them.
  - Scale 2 stays as it is, the coordinator's word: no machine we ship to has it without a graphics card.
- 2026-12-23T22:44Z The page is on main in c1bdf83fb. The faster blur goes in with the next tree.
- 2026-12-23T23:00Z Apps read the image's comparison again (T1093): Files' first frame is 36 ms slower there than on the older image, in 38 of 40 turns. That is this blur: on x86_64 with no graphics card it is 42.2 ms with it and 4.3 without, from the frame sent to told shown.
  - The faster blur takes about 17 ms of it away. The OS side measures it again with the sixth tree's pin.
- 2026-12-24T02:26Z checked: If it is a wait: repaired, with a check that fails without the repair. If it is painting: what it costs on a machine with a graphics card is on the list for the test PC
- 2026-12-24T02:26Z done

## Result

On main in 6327ce040: it was painting, the blur on the processor; it goes a row at a time now, 3.4 to 4.3 times as fast; kit run 51486420154 and desktop run 51480052883, read job by job (Linux arm64 and macOS). A machine with a card is on the list for the test PC.
