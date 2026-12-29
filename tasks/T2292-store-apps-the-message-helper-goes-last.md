---
id: T2292
title: Store apps: the message helper goes last, so that a browser ends cleanly at a sign-out
status: done
owner: os-coordinator
area: os
created: 2026-12-28
updated: 2026-12-29T02:46Z
parent: T2231
---

## Goal

When a person signs out, restarts or shuts down, an app from the store must be able to end cleanly.

Seen on the test PC on 2026-12-28 with the fifteenth's image: Chromium is stopped together with the small helper that carries its messages to the rest of the system (`xdg-dbus-proxy`, in the app's own scope). The browser loses the helper first and crashes. At its next start it says "Restore pages? Chromium didn't shut down correctly."

- Stopping the whole scope: a crash in 7 of 8 tries.
- The same signal to everything but the helper: no crash in 8 of 8 tries. In the three of them where the browser's own note was read, it had written down a clean end.
- Once the app is gone the helper ends by itself: within 0.15 s for each of four apps.

What to build: Flatpak starts the helper so that it ignores the end signal, and so it goes last, by itself. The limit of five seconds for every program stays as it is, for a helper that hangs.

## Done when

- [x] On an image, a store app that uses the bus at its end ends cleanly when its scope is stopped, and the test is red without the change
- [x] Nothing of the app is left behind afterwards, also when the app is ended by force
- [x] On the test PC, Chromium does not ask to restore pages after a sign-out

## Log

- 2026-12-28T04:02Z reworded the goal; it was:
  - When a person signs out, restarts or shuts down, an app from the store must be able to end cleanly.
  - Seen on the test PC on 2026-12-28 with the fifteenth's image: Chromium is stopped together with the small helper that carries its messages to the rest of the system (`xdg-dbus-proxy`, in the app's own scope). The browser loses the helper first and crashes. At its next start it says "Restore pages? Chromium didn't shut down correctly."
  - Stopping the whole scope: a crash in 7 of 8 tries. The eighth, a browser that had been open for longer, left no crash dump.
  - The same signal to everything but the helper: ended cleanly in 9 of 9 tries.
  - Once the app is gone the helper ends by itself: within 0.15 s for four apps.
  - What to build: Flatpak starts the helper so that it ignores the end signal, and so it goes last, by itself. The limit of five seconds for every program stays as it is, for a helper that hangs.
- 2026-12-28T04:03Z started
- 2026-12-28T04:08Z Patch 0015 written (the one spawn gets a child setup that ignores SIGTERM; 11 lines of C). bwrap 0.13.1 and xdg-dbus-proxy 0.1.9, the pins of the image, set no handler for SIGTERM and do not reset it; Flatpak ends the proxy by no signal. Test written as a step of G3. check-sources: 33 passed. Next: red run on a VM of main's image.
- 2026-12-28T04:13Z On a VM of main's image (run 52204526444, aarch64) the test is red without the patch: the app's bus call half a second after SIGTERM gets no answer, 3 of 3. Green there with a proxy started with SIGTERM ignored by a stand-in wrapper (not the patched Flatpak). Pushed fe7af0dbd to base/helper-last; run 52222358795 (image and G3).
- 2026-12-28T04:43Z Run 52222358795 (x86_64, image and G3) is green on fe7af0dbd with the patched Flatpak: the app's bus call during its end is answered, stop took 513 ms, nothing left after the stop and after flatpak kill. Not merged: the last run before a merge must be a full one. The Chromium look on the test PC is the coordinator's.
- 2026-12-28T04:43Z checked: On an image, a store app that uses the bus at its end ends cleanly when its scope is stopped, and the test is red without the change
- 2026-12-28T04:43Z checked: Nothing of the app is left behind afterwards, also when the app is ended by force
- 2026-12-28T04:50Z In the seventeenth joint branch (base/joint-17). Read there by the coordinator: a call on the bus is answered while the app ends, nothing is left after the stop or after a kill.
- 2026-12-28T06:32Z blocked: Built and in the seventeenth joint branch. Waits for that branch's run on an image, then it lands.
- 2026-12-28T13:56Z blocked: On main with the seventeenth joint branch. Left: on the test PC, Chromium does not ask to restore pages after a sign-out.
- 2026-12-29T02:46Z On the test PC, with the twenty-second image: Chromium with two pages open, signed out from the menu, signed in again. The desktop opened Chromium again by itself, and it did not ask to restore pages. Its own record says that it ended normally (`exit_type: Normal`). Signing out took 0.8 s, with eight windows open.
- 2026-12-29T02:46Z checked: On the test PC, Chromium does not ask to restore pages after a sign-out
- 2026-12-29T02:46Z checked: On the test PC, Chromium does not ask to restore pages after a sign-out
- 2026-12-29T02:46Z done
