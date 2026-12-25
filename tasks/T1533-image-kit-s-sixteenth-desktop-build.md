---
id: T1533
title: Image: Kit's sixteenth desktop build
status: in-progress
owner: t1524-pin15
area: os
created: 2026-12-25
updated: 2026-12-25T08:15Z
---

## Goal

The image carries the desktop's sixteenth joint version (f30cfed2e on main).

What a person notices: an app of ours no longer crashes when the desktop under it goes away, and Escape ends a drag (T1522, T1523).

It goes on one branch with the five small repairs (T1157, T1193, T247, T358, T397): one full run and one landing for both.

## Done when

- [ ] The image is built from f30cfed2e, with the vendored crates and packages of that commit
- [ ] The image's tests hold for what changed: an app of ours ends with status 1 and a line that says why when its compositor goes away, and no core dump is left
- [ ] A full run is green and read, and the result is on main

## Log

- 2026-12-25T07:51Z started
- 2026-12-25T07:54Z Prepared on base/desktop-pin16 from origin/main (f30cfed2e), committed and not pushed; base/small-faults is not merged.
  - 624cc29d2 pins the 12 elements at f30cfed2e. No Cargo or package lockfile changed, so no digest moves.
  - The next commit is the check: in G8's step on the session, the last compositor kill (with a copy of Files' unit that nothing stops with the session) is now made with a window open. Files must end with status 1 and say 'OS windowing error', and no Files process of the boot may have left a core dump.
  - No test tolerated a crash by name; G8's four kills read that Files stopped and came back, not how it ended. The core-dump reading now covers them.
  - own-elements check, the harness and unit tests and service-check-test pass. The new check has not run: no image built.
- 2026-12-25T08:13Z The pin and its new check are read and accepted. The five small repairs are merged in, then one push: the full run for both.
- 2026-12-25T08:15Z base/small-faults (597f656de) is merged (4e12ef379); local checks pass, seal-image-test in an OrbStack machine since it is Linux only. Pushed once with no job word; one full run, 51753638440.
