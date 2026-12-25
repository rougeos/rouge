---
id: T1397
title: Image test: an app opened from the launcher has the keyboard at once
status: done
owner: os-coordinator
area: os
created: 2026-12-24
updated: 2026-12-25T07:15Z
parent: T1284
---

## Goal

In the image's test an installed app opened from the launcher does not get the keyboard, because our small test client ignores the token the launcher hands it. Real apps (GTK, Qt, browsers) use theirs.

Kit asks to see that way hold in the image: with the token used, the app's window has the keyboard at once.

## Done when

- [x] The test client presents XDG_ACTIVATION_TOKEN with its first window (xdg_activation_v1)
- [x] G7 judges that the opened app's window has the keyboard at once, and, for a start without the token, that the window before has it back after about 6 s

## Log

- 2026-12-24T18:10Z base/desktop-pin12 (from main at 133b1f72b), committed locally: rouge-gfx-client presents XDG_ACTIVATION_TOKEN (cargo check passes); G7 opens it by a second entry that ignores the token (the keyboard comes back within 8 s) and by Zebra (the keyboard at once). Not run in an image yet; it goes into the one run of the next pin.
- 2026-12-24T18:12Z Also prepared as a second local commit, to be amended with the pin (T1360): --start open in the test session's compositor line, and G3 reads the lock's stage (open with the option, locked with it taken off). Waiting for Kit's twelfth joint build on main; nothing pushed.
- 2026-12-24T22:09Z In the image with T1483's pin and green (51669225441): G7 judges an app with its token and one without.
- 2026-12-25T07:15Z Held in two more full runs since (the desktop's fourteenth and fifteenth versions). Closed.
- 2026-12-25T07:15Z checked: The test client presents XDG_ACTIVATION_TOKEN with its first window (xdg_activation_v1)
- 2026-12-25T07:15Z checked: G7 judges that the opened app's window has the keyboard at once, and, for a start without the token, that the window before has it back after about 6 s
- 2026-12-25T07:15Z done

## Result

On main: the image's test opens an app from the launcher with its token and checks that its window has the keyboard at once, and one without the token, where the window before gets it back.
