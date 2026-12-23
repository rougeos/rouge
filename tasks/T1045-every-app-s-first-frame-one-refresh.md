---
id: T1045
title: Every app's first frame one refresh sooner
status: done
owner: t389-perf
area: kit
created: 2026-12-23
updated: 2026-12-23T22:44Z
---

## Goal

Every app's first frame comes one refresh sooner.

A trial for several windows (T820) saw it and did not look for it: a window asked for just before the renderer's loop runs has its first frame after 17.5 ms, and one made on the path we ship after 32.9 ms, about one refresh later. That was the renderer alone, on a hosted arm64 machine without a graphics card, 15 starts each. With processor drawing only, both are at 18 ms.

First it is measured on our own path: Node, the first commit, the wait for the first content, with our compositor, on both architectures. Only then the reason, and a repair if there is something to win.

## Done when

- [x] The first frame of a real app is measured both ways on both architectures, with our compositor
- [x] The reason for the refresh in between is known, or the page says that it is not there on our path
- [x] If there is something to win: a repair, with a check that fails without it

## Log

- 2026-12-23T21:07Z started: Started. First the question, before any repair: is the refresh there on our own start path (Node, first commit, the hold for the first content), under our compositor, on both architectures? Hosted jobs only.
- 2026-12-23T21:11Z The first trial runs, a hosted job for each architecture. In it one module starts the template app, Tasks and Files under our compositor, by turns: as shipped, with neither the device nor the fonts warmed at the start (what a window asked for just before the loop gets), with only the fonts warmed, and with the processor's painter alone. The renderer's bare example runs beside them as the control.
  - Read in the renderer's source, not measured: the three ways of the first trial differ at the start only in that warming. Our windows wait for the first commit, so the warming may be over before their first frame.
- 2026-12-23T21:21Z The first trial gave only its control, arm64 (gh-51438993290): the renderer's bare example, first frame from the process's start, median of 12.
  - under our compositor: 39.9 ms as shipped, 30.0 with the window asked for just before the loop, 27.3 with the processor's painter alone;
  - under sway: 32.2, 16.7 and 16.8.
  - So the difference is real there, and about 10 ms under our compositor. Our apps were not timed: my script asked the module for something it does not answer. It runs again on both architectures (gh-51440887536, gh-51440899658).
  - The renderer's next pin (T420) loads no graphics driver on a machine without a card, at the start too. What is measured here is main, before that.
- 2026-12-23T21:32Z The answer is no: our apps' first frame does not lose a refresh. Hosted jobs gh-51440887536 (arm64) and gh-51440899658 (x86_64), our compositor, no graphics card, 20 starts each way by turns. Median gain with nothing warmed at the start, with its 95 % range:
  - arm64: template 0.8 ms (0.3 to 1.4), Tasks 0.7 (0.2 to 1.9), Files 0.9 (within the error);
  - x86_64: template 2.5 ms (1.4 to 2.9), Tasks 3.6 (2.4 to 4.4), Files 2.3 (1.2 to 4.1).
  - The renderer's bare example in the same jobs: 37.0 against 25.8 ms on arm64, 35.2 against 27.4 on x86_64.
  - The reason: the renderer looks for a graphics device as its loop starts, and our window is made about 10 ms later for it. The window then waits at least 35 ms for the app's first commit, so that does not show.
  - What is left is that search too: warming only the fonts gave about the same times as warming nothing. T420, in the fifth tree, loads no driver there on a machine without a card.
  - Not measured: a machine with a graphics card.
  - No repair is proposed. The page is kit/docs/proposals/first-content.md, at a1d4e0a28 on kit/t1045-first-frame (one page, no code).
- 2026-12-23T21:32Z checked: The first frame of a real app is measured both ways on both architectures, with our compositor
- 2026-12-23T21:32Z checked: The reason for the refresh in between is known, or the page says that it is not there on our path
- 2026-12-23T21:33Z checked: If there is something to win: a repair, with a check that fails without it
- 2026-12-23T22:44Z done

## Result

The page is on main in 5f84601ff: our apps' first frame loses no refresh, so there is nothing to bring forward.
