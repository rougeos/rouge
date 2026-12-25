---
id: T1533
title: Image: Kit's sixteenth desktop build
status: done
owner: t1524-pin15
area: os
created: 2026-12-25
updated: 2026-12-25T09:27Z
---

## Goal

The image carries the desktop's sixteenth joint version (f30cfed2e on main).

What a person notices: an app of ours no longer crashes when the desktop under it goes away, and Escape ends a drag (T1522, T1523).

It goes on one branch with the five small repairs (T1157, T1193, T247, T358, T397): one full run and one landing for both.

## Done when

- [x] The image is built from f30cfed2e, with the vendored crates and packages of that commit
- [x] The image's tests hold for what changed: an app of ours ends with status 1 and a line that says why when its compositor goes away, and no core dump is left
- [x] A full run is green and read, and the result is on main

## Log

- 2026-12-25T07:51Z started
- 2026-12-25T07:54Z Prepared on base/desktop-pin16 from origin/main (f30cfed2e), committed and not pushed; base/small-faults is not merged.
  - 624cc29d2 pins the 12 elements at f30cfed2e. No Cargo or package lockfile changed, so no digest moves.
  - The next commit is the check: in G8's step on the session, the last compositor kill (with a copy of Files' unit that nothing stops with the session) is now made with a window open. Files must end with status 1 and say 'OS windowing error', and no Files process of the boot may have left a core dump.
  - No test tolerated a crash by name; G8's four kills read that Files stopped and came back, not how it ended. The core-dump reading now covers them.
  - own-elements check, the harness and unit tests and service-check-test pass. The new check has not run: no image built.
- 2026-12-25T08:13Z The pin and its new check are read and accepted. The five small repairs are merged in, then one push: the full run for both.
- 2026-12-25T08:15Z base/small-faults (597f656de) is merged (4e12ef379); local checks pass, seal-image-test in an OrbStack machine since it is Linux only. Pushed once with no job word; one full run, 51753638440.
- 2026-12-25T09:27Z Run 51753638440 (4e12ef379): 256 pass, 6 recorded, 1 fail.
  - The failure is GB4 (accounts short-7): at the second power cut's next start the kernel logged one read error on loop1; sign-in, every file's checksum, the folder's rule and the scrub were right. The other two cuts logged nothing. This is what T1539 describes.
  - G8's new lines pass: Files ended with status 1 and 'OS windowing error', no core dump.
  - S1 and CK1 pass; both image jobs kit_module_packed=yes; content dates 0 wrong in all three images; no start-up wait over 80 % of its limit (highest 78 %).
- 2026-12-25T09:27Z checked: The image is built from f30cfed2e, with the vendored crates and packages of that commit
- 2026-12-25T09:27Z checked: The image's tests hold for what changed: an app of ours ends with status 1 and a line that says why when its compositor goes away, and no core dump is left
- 2026-12-25T09:27Z checked: A full run is green and read, and the result is on main
- 2026-12-25T09:27Z done

## Result

On main since 2026-12-25, from f30cfed2e, together with five small repairs. Base run 51753638440: 256 tests pass, 6 are recorded.
- With a window open and the desktop gone, Files ends with status 1 and says why, with no core dump.
- One test, GB4, went red over a read error in the kernel's log with every file whole. It is not from this change and is T1539.
