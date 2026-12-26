---
id: T439
title: Window: an app states its window's minimum size
status: done
owner: t674-canvas-zoom
area: kit
created: 2026-12-22
updated: 2026-12-23T19:34Z
---

## Goal

An app has no way to say how small its window may get.

Found in T410 (2026-12-22): the renderer keeps a window at its stated minimum on Linux, and ours defaults to 420x400. The agent canvas got a launcher option for its own case, but there is no prop on the window for it, so an app whose window should shrink below its opening size (a small utility, a palette) cannot ask on Linux. On macOS every size asked is given, below the minimum too, so the two systems differ today.

What is wanted: a minimum size (and, if it comes for free, a maximum) as a prop of the window, the same on Linux and macOS, with the default written down.

## Done when

- [x] A window prop states the minimum size; the window cannot be made smaller by the person or by the app on Linux and macOS, shown by a check on each.
- [x] The default minimum is written in the docs, and the canvas uses the prop instead of its launcher option.
- [x] Checked by the coordinator and on main; an entry in the notes for app authors.

## Log

- 2026-12-23T17:18Z assigned: t674-canvas-zoom
- 2026-12-23T17:18Z started
- 2026-12-23T17:20Z Design: `<Window minSize={{ width, height }}>` over `kit.minSize` over the default, changeable while the window is open; a window smaller than its new minimum grows to it.
  - No renderer change. A maximum is left out: the compositor maximizes and tiles past one, so it is not free.
- 2026-12-23T17:24Z Written on `kit/t439-window-min` (be188f774), from `kit/joint-j4`: the prop, its batch field, the backend, the canvas on it, the docs.
  - Checks: a plain test (4 pass), and `min-prop`, a person's drag and a size asked, on Linux and in the macOS job. The first compile runs on a hosted runner: gh-51393747091.
- 2026-12-23T17:39Z The first trial (gh-51393747091) found a fault of the change: on Wayland a new minimum alone, with nothing else to draw, left the window never at rest, because the renderer takes the last frame to be out of date and none was asked for.
  - Fixed at 56abc30d9: the batch draws a frame. The check has a name for it, window.min-prop.rests.
  - Everything else in that trial passed, and the first break failed where it should. The new head's trial is gh-51396777465.
- 2026-12-23T17:51Z Ready for the joint tree: kit/t439-window-min at 0eb6b1e09. The trial on arm64 (gh-51396777465) passed, and the check fails without the mend.
  - Not run yet: macOS and x86_64.
- 2026-12-23T17:51Z checked: The default minimum is written in the docs, and the canvas uses the prop instead of its launcher option.
- 2026-12-23T18:57Z Read in tree C's run (51407557066): window.min-prop passes on Linux arm64 (9 checks) and on macOS (8, without .next, which is Linux's own), 0 failures.
  - x86_64 was skipped in that run.
- 2026-12-23T18:57Z checked: A window prop states the minimum size; the window cannot be made smaller by the person or by the app on Linux and macOS, shown by a check on each.
- 2026-12-23T19:34Z checked: Checked by the coordinator and on main; an entry in the notes for app authors.
- 2026-12-23T19:34Z done

## Result

On main in 153c352a7. Its checks pass on Linux arm64 and on macOS; kit run 51407557066 and desktop run 51407565533, read job by job (Linux arm64 and macOS).
