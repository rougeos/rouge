---
id: T956
title: Compositor: a window fitted after a change of scale hangs below the screen
status: done
owner: t310-lock
area: kit
created: 2026-12-23
updated: 2026-12-23T20:09Z
---

## Goal

After a change of the display's scale the compositor fits the windows again. One was left with 64 points of its height below the screen.

Seen in a hosted check of T879: an output of 600 by 400 at scale 2, and the test window at 0, 64 with a size of 584 by 400. It had been 600 by 328 before the change.

## Done when

- [x] It is known who gave the window that size and that place: the compositor's fitting or the app
- [x] After a change of scale every window that is not zoomed lies whole in the usable part of the screen, or as much of it as its smallest size allows with its title bar in reach; a check sees it and fails without the repair

## Log

- 2026-12-23T18:15Z started: Reading how the compositor fits a window after a change of scale, on kit/joint-k2, and what the app does with the size it is told.
- 2026-12-23T18:19Z Found by reading, not yet shown by a test: the place is the compositor's and the size is the app's own.
  - The compositor fits the window to 600 by 328, although the window has said that its smallest height is 400 (the framework's default for a window opened at 600 by 400). The app obeys that once.
  - Once the app has answered, the compositor's later messages to the window carry no size. The next one, sent as the keyboard leaves or comes back with a menu, makes the app choose again: 600 held to the 584 it was told as its room, and 328 raised to its smallest height, 400. That is exactly the 584 by 400 seen.
  - A headless step is written on kit/t956-fit-after-scale (from kit/joint-k2), in the check's scale_after: seven cases, each looked at after the change, after the window's client has chosen its size again, and back at scale 1. It runs now on the compositor as it is, where it should fail (gh-51404963412).
- 2026-12-23T18:22Z The headless step shows it on the compositor as it is (gh-51404963412): 16 of its 18 lines fail, the same on both renderers.
  - A window of 640 by 400 with a smallest height of 400 is asked for 640 by 328 at 0, 64. Once its client has had a configure that asks for no size, it is 624 by 400 at the same place: the fault as it was seen.
  - Beside it: a window the person moved can end 500 points past the side, and a window a little narrower than the screen loses its width; neither goes back to its size and place when the scale does. A window opened at the new scale has the fault too.
  - The repair is 73abfc04b, now being compiled and checked with the unit tests, clippy, nine steps of the headless check and the framework's own app (gh-51405652388).
- 2026-12-23T18:25Z The repair's first form did not compile (gh-51405652388): one type the compiler could not tell. Mended; the same job runs again (gh-51406280380).
- 2026-12-23T18:35Z The repair does what the rule says (gh-51406280380, 3a4d1de79, arm64): unit tests, clippy and nine steps of the headless check on both renderers, 596 PASS.
  - The framework's own app, in the case where it was seen: 600 by 400 at 0, 56 after the change to 2, with a menu open, after it closed and after a press; back at 1 it is where it was.
  - One line of the new check was red, by its own fault: its window took no notice of its room as it opened and kept to it later, which our apps never do. It keeps to it from its first frame now (9ed32e626).
  - Each part of the repair is now taken out in turn, seven ways, to see that the check fails without it (gh-51408477678). The full headless check follows.
- 2026-12-23T18:44Z Seven parts of the repair taken out in turn (gh-51408477678): the check fails for six of them. It did not see the seventh, a window asked to be narrower than its smallest width, as none of its windows was too wide.
  - Three such cases are added, and the three faults of that kind run now (gh-51410285851).
- 2026-12-23T18:49Z The three width faults are seen, and the check passes as it is, 25 lines (gh-51410285851). So each of the repair's parts, nine faults in all, fails the check when it is taken out.
  - On the coordinator's new base (kit/base-d2, cb51f8ab5) as kit/d-fit-after-scale, 4edd972b0: two commits, the check and the repair, no conflict. A job compiles it and runs the unit tests, clippy and the nine steps it touches (gh-51410559862).
  - The full headless check is the coordinator's, once for the whole tree.
- 2026-12-23T18:58Z checked: It is known who gave the window that size and that place: the compositor's fitting or the app
- 2026-12-23T18:58Z checked: After a change of scale every window that is not zoomed lies whole in the usable part of the screen, or as much of it as its smallest size allows with its title bar in reach; a check sees it and fails without the repair
- 2026-12-23T18:58Z Ready for the coordinator: kit/d-fit-after-scale at 4edd972b0, on kit/base-d2. Job gh-51410559862 passed on arm64: 278 unit tests, clippy, nine steps of the headless check on both renderers, 611 PASS and 0 FAIL.
  - Not run on this base: the framework's own app (it was right on the earlier base, gh-51406280380), the whole headless check, and x86_64.
  - The step scale_after takes 14 to 15 s now; its entry among the measured times says 12.
  - Seen by reading only, and not changed: our renderer holds a window to its told room again at every configure without a size. So a window an app itself makes larger than that room would shrink when the keyboard leaves it, at any scale.
- 2026-12-23T20:09Z done

## Result

On main in a21ca6ecb: after a change of the display's scale every window lies whole on the screen; kit run 51420238207 and desktop run 51420244117, read job by job (Linux arm64 and macOS).
