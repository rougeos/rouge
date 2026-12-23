---
id: T904
title: Compositor: a window's outermost pixel is too dark at a scale between whole numbers
status: done
owner: t530-blur
area: kit
created: 2026-12-23
updated: 2026-12-23T18:31Z
---

## Goal

At a scale between whole numbers, a window whose app draws at a whole scale has its outermost pixel too dark when the software painter draws it: 198 where 240 is meant, at 1.5.

It is the same cause as the shadow's step that T795 removed, for an app's own picture this time. The graphics card's painter is right.

Found while measuring T795, 2026-12-23. It was there before that change.

## Done when

- [x] It is known whether our own apps' windows show it, and which others do
- [x] The outermost pixel is the app's own color at 1.25, 1.5 and 1.75 on the software painter, as on the graphics card's
- [x] A check fails without the change

## Log

- 2026-12-23T16:09Z started
- 2026-12-23T16:11Z Which clients show it, measured with the test client on both painters at 1.25, 1.5 and 1.75, all four sides:
  - One that draws at 1 whatever it is told: yes, 215, 198 and 187 where 240 is meant.
  - One that draws at the next whole scale (2), and one that draws at the exact scale: no, their outermost pixels are the same on both painters.
  - So it needs a picture that is enlarged: then the outermost pixel is read partly outside the picture. One that is shrunk or shown one for one is never read there.
  - Next: a window of our own app framework, on our compositor.
- 2026-12-23T16:21Z Our own apps do not show it. The components' app window on our compositor (hosted jobs gh-51378801155 and gh-51379393442), at 640x400 at 1, 1.25, 1.5, 1.75 and 2, and at 641x403 at 1.25, 1.5 and 1.75: its buffer is exactly the pixels it covers, and the outermost pixels along the four sides differ by 1 of 255 at most between the two painters.
  - Not looked at: our menus' and other popups' own surfaces.
  - So it is for apps that draw at 1 whatever they are told, and for a picture an app has enlarged (a video).
  - The change, on kit/t904-outermost-pixel, not compiled yet: the software painter draws the outermost pixels of an enlarged picture apart, each from the nearest pixel of the picture. The rest is drawn as before.
- 2026-12-23T16:21Z checked: It is known whether our own apps' windows show it, and which others do
- 2026-12-23T16:25Z First compile of f80cea333 on the build machine: it builds, 231 unit tests pass, clippy is clean.
  - The new check (step outermost) on the build of before: it fails in all 8 cases on the cpu painter and passes in all 8 on OpenGL ES. It also shows two cases that were only guessed: a picture an app has enlarged at scale 1 (191 for 240), and a window that draws at 1 at scale 2 beside such a picture (180).
  - At a corner, where both sides are read outside, it was darker still: 164 at 1.5.
  - The check on the build of after did not run, for a mistake in my job; it runs now.
- 2026-12-23T16:37Z The change works. The new check on the build of after: exactly 240 in all 8 cases on both painters; nine steps around it, 530 PASS, 0 FAIL.
  - Pictures of before and after at five scales: at 1 and 2 nothing changes on either painter. At 1.5 only the one-pixel outlines of the three windows change, and the whole picture is then within 1 of 255 of OpenGL ES's; before it was up to 76 off. Looked at magnified.
  - A frame with three windows that draw at 1, both builds in turns on the cpu painter: at 1.5, 1.95 ms before and 1.98 after; at 1 and at 2 no change.
  - Main is merged: f69337dd6, holding only this change against main.
  - Waiting for the build machine, which is short of space: what one large enlarged video costs. The coordinator's condition for the change is that it costs nothing one can measure.
- 2026-12-23T16:37Z checked: A check fails without the change
- 2026-12-23T17:12Z What an enlarged video costs on the cpu painter: ten starts of each build in turns on one hosted runner (gh-51389529045), medians of 100 frames.
  - 640x360 at 1600x900: 5.25 ms before and after. 160x90 at 1600x900: 3.38 before, 3.36 after. 320x180 at 400x225: 0.72 before, 0.73 after.
  - 1280x720 at 1600x900: 8.35 ms before (8.35 to 8.36), 8.38 after (8.37 to 8.39): 0.03 ms more, small but measurable. Whether that is worth it is the coordinator's to say.
  - Main is merged again: 864034730. It compiles; the unit tests and the steps ran on f80cea333, before that merge, and there is no desktop run yet.
- 2026-12-23T18:31Z checked: The outermost pixel is the app's own color at 1.25, 1.5 and 1.75 on the software painter, as on the graphics card's
- 2026-12-23T18:31Z done

## Result

On main (5947d41d2): a window's outermost pixel is as light as the rest of its edge at every scale. A large enlarged video costs 0.03 ms more a frame, accepted. Read in desktop run 51403937776.
