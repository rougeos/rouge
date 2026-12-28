---
id: T1828
title: Sound: the PC's beeper is not a sound output
status: done
owner: os-coordinator
area: os
created: 2026-12-26
updated: 2026-12-27T06:25Z
---

## Goal

Sound comes out where a person expects it, and never out of a PC's internal beeper.

On the test PC nothing is plugged into the headphone jack, and the desktop took the beeper as the main output, although a screen and a digital output were there. Whoever starts a film hears nothing.

The kernel offers the beeper as a sound card of its own. We do not load that driver.

## Done when

- [x] The beeper is not among the sound outputs in the image, held by a test
- [x] On the test PC the main output is a real one after a start

## Log

- 2026-12-26T23:00Z Seen on the test PC with the driver taken away by hand: the main output is then a real one. The repair is one line that keeps the driver from loading by itself, committed on base/no-beeper (local); it goes in with the next joint branch. Test G24 has a new check for it.
- 2026-12-27T01:20Z In the eighth joint branch; its full run has started (52037241345).
- 2026-12-27T03:55Z checked: The beeper is not among the sound outputs in the image, held by a test
- 2026-12-27T03:55Z On main with the eighth joint branch; the image test (G24) shows that the beeper is no sound output. Left: the main output after a start on the test PC, with the next image.
- 2026-12-27T06:25Z checked: On the test PC the main output is a real one after a start
- 2026-12-27T06:25Z done

## Result

The beeper is no longer among the sound outputs. Seen on the test PC with main's image 1.20261227.6353: after a start the main output is a real one.
