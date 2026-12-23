---
id: T959
title: CI: link the headless scrolling tool without the optimizer, if no number moves
status: done
owner: t656-app-package
area: kit
created: 2026-12-23
updated: 2026-12-23T19:34Z
parent: T542
---

## Goal

The build job spends about 90 s linking the headless scrolling tool (`scroll_trace`) with the renderer, and every verdict waits for it.

T542 cut the same kind of link from 77 s to 17 s by turning the optimizer off for the one crate that is linked.

Measure the same setting for this tool. Its output is what the conformance checks of scrolling are read from, so it is taken only if their numbers are the same with it. If any number moves, the tool stays as it is.

No change of the workflow file.

## Done when

- [x] The time of scroll_trace's link in the build job with the setting and without it, on arm64
- [x] The conformance checks' numbers with both builds compared; the setting is taken only if none moves

## Log

- 2026-12-23T18:12Z One hosted job (gh-51403740287, Linux arm64) links the tool both ways and times it.
  - It runs the scrolling checks with each, and compares the raw output of both on every gesture the checks feed them, byte for byte.
- 2026-12-23T18:20Z checked: The time of scroll_trace's link in the build job with the setting and without it, on arm64
- 2026-12-23T18:20Z checked: The conformance checks' numbers with both builds compared; the setting is taken only if none moves
- 2026-12-23T18:20Z Measured on Linux arm64 (gh-51403740287): the link takes 22 s with the setting and 93 s without.
  - The tool's output is the same bytes in all 289 traces the scrolling checks ask for, and all 76 checks pass with both builds.
  - One line of those checks differs between the two runs, mac-list.drawn. It does not use the tool: it times a live window, and it moves as much between ordinary runs.
  - The change is on kit/t959-scroll-link, on top of T542's branch. Not run: x86_64, and the stage in the workflow itself.
- 2026-12-23T18:32Z In the joint tree C (3703f545c). Kit run 51407557066 is the first of the workflow with the new link.
- 2026-12-23T19:02Z Tree C's run (51407557066, arm64): the build job made scroll_trace with the new setting, and conformance passed with it, the scroll checks included (260 passes, no failure, one known).
  - x86_64 is still building.
- 2026-12-23T19:33Z x86_64 of the same run (51407557066): conformance passed with the new link, 259 passes, no failure, one known.
  - One line was not judged there, canvas.switch, a timing of the canvas: the runner was 2.08 times slower than its reference. It passed on arm64 and does not use the scrolling tool.
  - Nothing is left here for me: it is done once tree C is on main.
- 2026-12-23T19:34Z done

## Result

On main in f81cce581: the build job is 71 s shorter, and all 289 recorded glides are the same byte for byte; kit run 51407557066 and desktop run 51407565533, read job by job (Linux arm64 and macOS).
