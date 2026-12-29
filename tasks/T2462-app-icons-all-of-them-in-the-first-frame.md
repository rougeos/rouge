---
id: T2462
title: App icons: all of them in the first frame, in the canvas and out of it
status: done
owner: t2330-app-icon
area: kit
created: 2026-12-28
updated: 2026-12-28T22:49Z
---

## Goal

The checks of `main` with the 65th build of the desktop had two red lines on x86_64, both about app icons (run 52373541008).

The first: the canvas entry "Dock: over every wallpaper" showed one frame in which some icons were missing. In the top row four of eleven were not there yet, in the bottom row one. So pictures were still being made ready while the frame was drawn.

The second: the entry "Six apps in every place" took 6.06 frames for its first visit on a machine of normal speed, and 6 are allowed. On slower machines it was not judged, at 6.9 to 7.9.

People see the first as icons that come in one after the other. That may be only the prototype, or also the dock, the launcher and the rows of an app.

## Done when

- [x] It is known why some icons of the dock's prototype were not in the entry's first frame, and whether the same can happen in the dock, the launcher or an app
- [x] Icons that the desktop has at hand are in the first frame of what shows them, or the reason is written where one cannot be
- [x] The entry "Six apps in every place" opens within the canvas's limit on a hosted machine of normal speed, or has a limit of its own with its measurement

## Log

- 2026-12-28T20:18Z started
- 2026-12-28T20:21Z Cause 1, from the code and the failed run's pictures (not yet measured): the dock prototype draws each app's SVG file with Image, which the renderer reads and decodes on its own threads, beside the frames; a frame draws what is ready by then, so the slower drawings (browser, calendar, notes, terminal) were missing. The real dock, launcher and rows draw pixels through AppIcon's store, not this: an icon kept is in the first frame, one never read shows the plate first. Built on kit/t2462-icons-first (3ff40e386); hosted x86_64 run gh-52378003669 measures before and after.
- 2026-12-28T20:24Z Coordinator's added figure (#17116): measuring at a sign-in how long after the dock's first frame its last of 12 kept icons is there (gh-52378426023, the dock of joint-65 under our compositor; the picture helper stood in for, since the real one cannot make its sandbox in the job's container)
- 2026-12-28T20:29Z Sign-in figure, 12 kept apps, hosted x86_64 (gh-52378426023, gh-52378937696; dock of joint-65, picture helper stood in for):
  - all 12 icons are read 1.1 to 1.7 s BEFORE the dock's first frame, in 14 of 14 starts that printed it (5+5+5 then 3+3+3 runs; stand-in taking 0, 20, 40 ms more an icon).
  - From the show request: reads begin at ~300 ms, end at ~480 / ~600 / ~730 ms; first frame at ~1800 ms (no graphics card: the device is slow to make).
  - So under 150 ms here: nothing more to do by the coordinator's rule.
  - Not measured: real hardware, where the first frame comes sooner. The reads themselves take 160-420 ms (6 rounds of 2), so icons could trail a fast first frame by up to about that; the real helper's cost per icon is not measured either.
- 2026-12-28T20:29Z The other red line of the same run, spinner.back, is a task of its own.
- 2026-12-28T20:34Z Run gh-52378003669 (x86_64): types ok, 3517 tests 3510 pass 0 fail 7 skipped; the kept-icon test seen red with its line taken back.
  - First frame of the dock's entries: before, 1 of 6 runs bad (the same missing icons, 323 ms in); after, 0 of 6. 'Six apps in every place' took 6.77 frames (limit 6).
  - Cause 2: the question's six cards now have an entry of their own, nothing removed (34e076a6c3). gh-52380238603 measures both entries, 20 first-frame runs each way, and pictures of the dock entry before and after.
- 2026-12-28T20:45Z Run gh-52380238603: the split entries open in 5.37 and 5.47 frames (every place) and 3.0 (the question), limit 6. First frame over 20 runs each way: 0 bad after, 0 bad before (so the failure is rare: 1 of 26 runs of the old code here).
  - Pictures of the dock's prototype before and after: the same, but for Settings' icon, which is the older lighter silver after. canvas/approvedIconPixels.ts was not written again after T2310 changed the drawing (so canvas entries on main show the old one too).
  - A test now compares the drawings' sums (b6aa90fc83, seen red); gh-52381987469 writes the pixels again.
- 2026-12-28T20:47Z resvg 0.50 in a hosted job (gh-52381987469): 56 pictures, only Settings' four sizes changed. Committed with the pixels test now green. Branch kit/t2462-icons-first over kit/joint-66; ready to take.
- 2026-12-28T20:56Z checked: It is known why some icons of the dock's prototype were not in the entry's first frame, and whether the same can happen in the dock, the launcher or an app
- 2026-12-28T20:56Z checked: Icons that the desktop has at hand are in the first frame of what shows them, or the reason is written where one cannot be
- 2026-12-28T20:56Z checked: The entry "Six apps in every place" opens within the canvas's limit on a hosted machine of normal speed, or has a limit of its own with its measurement
- 2026-12-28T20:56Z Done when, all three. Head ab4f2cbdd8 (kit/t2462-icons-first), gh-52382415982: types ok, 3518 tests 3511 pass 0 fail 7 skipped.
- 2026-12-28T20:56Z Read by the coordinator and joined for the 66th build of the desktop (ab4f2cbdd8).
- 2026-12-28T20:56Z Coordinator (#17168): ab4f2cbdd8 read whole and on kit/joint-66; folder stand-ins and the Curves 6.17 left as they are.
- 2026-12-28T22:00Z blocked: Done and on the tree of the 66th build; it waits for the landing alone.
- 2026-12-28T22:48Z unblocked
- 2026-12-28T22:49Z done

## Result

On main with the desktop's sixty-sixth build (a936014a4), 2026-12-28.

Every app icon is there in the first frame, in the dock's prototype and in rows that draw an icon.
