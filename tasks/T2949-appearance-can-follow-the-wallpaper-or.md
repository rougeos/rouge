---
id: T2949
title: Appearance can follow the wallpaper or keep a chosen accent
status: done
owner: kit-coordinator
area: kit
created: 2026-12-31
updated: 2026-12-31T19:58Z
parent: T497
---

## Goal

The approved Personal setup screen has a Match Wallpaper switch. Pick Sunset, then Glacier. Orange should become blue when matching is on. Turn matching off and pick Sunset again. Blue should stay blue.

Kit exposes the accent color and the path of a wallpaper copy. Apps needs to distinguish matching from a manual choice even when their colors are identical, including after reopening setup or changing the wallpaper in Settings.

## Done when

- [x] Agree with Apps how the setting and the matching accent for a built-in picture are stored and read. Describe what happens for a picture chosen outside the collection.
- [x] Check both directions, an unchanged color, a restart and a refused write. Provide the interface and its fake for setup and Settings.

## Log

- 2026-12-31T12:10Z Proposed to Apps: a setting of its own, apart from the accent, so that equal colors never matter. The system changes the accent with the wallpaper while it is on; choosing an accent by hand turns it off.
  - Built-in pictures carry their accent; a person's own picture takes the nearest one, or none where the picture has no clear color.
  - Begins after T2947, in the same part of the code.
- 2026-12-31T12:51Z assigned: t2949-match-wallpaper
- 2026-12-31T12:51Z Agreed with Apps in all points; T2947 is in, so this starts, on build 87. On at the start in setup, absent stays off, turning it on matches at once, turning it off keeps the color. The five pictures come as WebP, each with a small file beside it that names its color.
- 2026-12-31T12:51Z started
- 2026-12-31T12:53Z Names for Apps (kit/t2949-match-wallpaper):
  - appearance.settings: accentFollowsWallpaper: boolean | undefined, read and written like the other keys. Writing accentColor (any value, also the present one or undefined) writes it false in the same write.
  - wallpaper.settings: choice: "picture" | "gradient" | undefined (new, read only; undefined = nobody has chosen). Writing picture: undefined chooses the gradient by hand.
  - Proposed: matching the gradient leaves the accent as it is (it has no clear color, and nothing changes under a person).
  - The wallpaper and the accent are in two files (the compositor reads one, the portal the other). The helper prepares both, then renames both under one lock, and repairs the pair at its next start if ended between the two.
- 2026-12-31T13:06Z Written on kit/t2949-match-wallpaper (e028662bd0). The new checks failed on the old code and pass on the new (helper part). Reading the color adds 21 ms and under 1 KB to the draw of a picture already tried. Full helper and package checks are running on both processors.
- 2026-12-31T13:06Z checked: Agree with Apps how the setting and the matching accent for a built-in picture are stored and read. Describe what happens for a picture chosen outside the collection.
- 2026-12-31T13:29Z Helper checks pass on both processors but for two clippy complaints found by the first run, fixed in 4dd94a3de8 (arm64: clippy clean, 1062 PASS, no FAIL). The desktop run on e028662bd0 is green; the kit run is started again on 4dd94a3de8.
- 2026-12-31T14:16Z Tried with the real picture helper on arm64: Apps' five lossless WebP pictures are taken and get exactly their side files' colors. Choosing a 6000x4000 picture takes 0.17 s (JPEG), 0.31 s (PNG), 0.49 s (WebP); the helper's peak memory is 8 MB. kit/joint-87 is merged into the branch (a585a2486f) for the repaired checks, and the kit run with x86_64 is started again.
- 2026-12-31T15:03Z Read whole by the coordinator. One fault to repair before it joins build 87: if the second of the two files cannot be put in place, the new wallpaper's copy was removed although it had been chosen. Three small points besides.
- 2026-12-31T15:06Z The coordinator's four points are done on 66f4d29a1e (kit/joint-87 merged): an accent that fails after the wallpaper's file is in place no longer fails the choice; a start takes the lock only where something is to be put right (both red first); the computer's stand-in is as it was, behind a new small file.
  - The red job 52973289797 was my own diagnostic for the disk tests, a grep that matched nothing; it was not the helper's check.
  - Without their side files, through the real picture helper: Glacier gets blue, Sunset red; Fog, Spectrum and Night have no clear color and leave the accent. The five are smooth gradients, not photographs.
- 2026-12-31T15:16Z The repair is read, accepted and joined into build 87 (549b6d7b9b). On both processors: 63 accent, 44 wallpaper and 104 appearance checks pass, clippy clean (hosted runs 52987400647 and 52987414776; they are marked failed only because the command ends with a search for failures that found none).
  - Left: seen on an image, with Settings and setup.
- 2026-12-31T15:26Z checked: Check both directions, an unchanged color, a restart and a refused write. Provide the interface and its fake for setup and Settings.
- 2026-12-31T15:26Z Finished for landing at 66f4d29a1e. On both processors: clippy clean, 199 unit tests, 63 accent, 44 wallpaper and 104 appearance checks, no FAIL; the system package's typecheck and 713 tests, 0 fail (arm64). Those three jobs show red only because their last command was a search that found nothing.
  - Kit run 52984934040 (before the four last changes): one red, app-menus.slow in behaviour-9, a menu timing check that was green on the same code in two runs before; its x86_64 framework jobs did not run.
- 2026-12-31T17:06Z No agent is at work on it: the piece is finished and in build 87. Its whole kit run 52995873507 is green on arm64 and in its x86_64 half; the task is looked at again when the build lands on main.
- 2026-12-31T18:45Z No agent is at work on it: the piece is finished and in build 87 (538424b461), whose last whole runs on both processors are going (kit 53018120466, desktop 53018124087). Looked at again when the build lands on main.
- 2026-12-31T19:21Z assigned: kit-coordinator
- 2026-12-31T19:58Z done

## Result

On main with the desktop's 87th build (8c1d063d72), green on both processors.
The accent can follow the wallpaper, and any color chosen by hand turns that off. Settings and setup are looked at with it on image 38 (T2726, T497).
