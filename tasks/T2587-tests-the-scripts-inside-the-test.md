---
id: T2587
title: Tests: the scripts inside the test machine wait with one helper
status: done
owner: os-coordinator
area: os
created: 2026-12-29
updated: 2026-12-29T18:12Z
---

## Goal

44 of 67 scripts that run inside a test machine have a way to wait of their own. Several false alarms came from such a wait that ended too early, or judged something that came later.

One helper waits for the very state that is judged, has an end, and says what was there instead. New scripts use it, and an old one when it is changed; there is no sweep over all of them.

## Done when

- [x] The helper is there with its own test, seen red
- [x] os/README.md says who uses it and when

## Log

- 2026-12-29T10:57Z started
- 2026-12-29T11:04Z One wait helper with unit tests, used in three scripts; committed locally, not yet run on an image.
- 2026-12-29T11:04Z checked: The helper is there with its own test, seen red
- 2026-12-29T11:04Z checked: os/README.md says who uses it and when
- 2026-12-29T11:06Z The helper is written, tested and read. Three scripts use it; they run for the first time with image 27.
- 2026-12-29T18:12Z On main with images 27 and 28 (5388602ded), after a green full run on both architectures.
- 2026-12-29T18:12Z done
