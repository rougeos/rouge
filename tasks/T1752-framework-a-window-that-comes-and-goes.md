---
id: T1752
title: Framework: a window that comes and goes left 13 KB behind, once
status: done
owner: kit-coordinator
area: kit
created: 2026-12-26
updated: 2026-12-26T20:25Z
---

## Goal

In main's whole run of 2026-12-26 (51986543703, x86_64) an app that opened and closed 120 windows, one after the other, had 12.8 KB more in use for each. The check allows 10 KB.

Nine other readings on both processor types lie between -1.9 and 3.4 KB. So it is one jump, or something that is kept only sometimes.

## Done when

- [x] It is known whether memory grows with each window, or jumps once
- [x] What is kept is let go, or the check reads so that one jump is not taken for a leak

## Log

- 2026-12-26T18:32Z Two trials run, one on each processor type: twelve times 550 windows, read at every fortieth. A jump shows as one step, a leak as a slope.
- 2026-12-26T18:46Z It is no leak. Thirty-six runs of 550 windows each: between -3.2 and 2.0 KB a window, by the line through thirteen readings.
  - On x86_64 one reading of the memory in use is up to 1.8 MB off, and the check compared two of them. So it said more than 10 KB where nothing was kept, about once in twenty-five.
  - The check now takes the slope through nine readings. A trial with 20 KB kept of each window on purpose is running, to see it red.
- 2026-12-26T18:46Z checked: It is known whether memory grows with each window, or jumps once
- 2026-12-26T18:59Z The changed check was tried on both processor types, 12 runs each: as it is, 6 of 6 green on both (x86_64: -2.5 to 4.5 KB a window, arm64: 0.8 to 3.5); with 20 KB kept of each window on purpose, 6 of 6 red on both (16.4 to 20.5 and 18.4 to 22.4 KB). The limit stays 10 KB. Runs gh-51992111337 and gh-51992117709. It lands with the next build.
- 2026-12-26T18:59Z checked: What is kept is let go, or the check reads so that one jump is not taken for a leak
- 2026-12-26T20:25Z done

## Result

On main (186cef199). Memory did not grow with each window: it jumps once. The check now reads nine times and compares the slope, so that one jump is not taken for a leak.
