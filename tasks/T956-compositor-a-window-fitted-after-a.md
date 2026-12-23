---
id: T956
title: Compositor: a window fitted after a change of scale hangs below the screen
status: in-progress
owner: t310-lock
area: kit
created: 2026-12-23
updated: 2026-12-23T18:25Z
---

## Goal

After a change of the display's scale the compositor fits the windows again. One was left with 64 points of its height below the screen.

Seen in a hosted check of T879: an output of 600 by 400 at scale 2, and the test window at 0, 64 with a size of 584 by 400. It had been 600 by 328 before the change.

## Done when

- [ ] It is known who gave the window that size and that place: the compositor's fitting or the app
- [ ] After a change of scale every window that is not zoomed lies whole in the usable part of the screen, or as much of it as its smallest size allows with its title bar in reach; a check sees it and fails without the repair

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
