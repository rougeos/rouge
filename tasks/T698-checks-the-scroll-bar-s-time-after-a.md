---
id: T698
title: Checks: the scroll bar's time after a glide reads short on a slow machine
status: in-progress
owner: t298-bar-pictures
area: kit
created: 2026-12-23
updated: 2026-12-23T09:40Z
---

## Goal

The check for how long a scroll bar stays after a glide judges the bar, not the machine's speed.

scroll-bar.holds-after-glide failed on x86_64 on 2026-12-23 (run 51285102852): 0.527 s where it wants 0.7 s, on a branch that touches nothing of it. The kept runs read 0.595 to 0.726 s for the same bar, so the reading leans low.

By reading: the check asks for a strip of the window and for the offset in turn. It counts from the end of the last reading that saw the content move to the start of the first one that saw the bar fade. On a slow machine each reading is long, and the time between is taken off the bar's.

## Done when

- [ ] The verdict takes both ends of what the readings can say: the bar's time lies between two values, and 0.7 s must be between them within the frame's own error. The bound is argued in the check, not loosened
- [ ] Seen to fail with the hold made 0.4 s and 1.0 s, and to pass ten times pinned at 2 processors
- [ ] The other timed checks of scroll_bar.py read for the same lean

## Log

- 2026-12-23T09:08Z started
- 2026-12-23T09:08Z Read the check. The coordinator's reading of the cause holds.
  - The stop is known only to lie between the reading before the last change and the one that saw it. The check takes the late end of that. The fade is known only to lie between the last full picture and the first faint one, and it takes the early part of that. So the time between readings is always taken off.
  - The branch will be kit/t698-glide-hold, from main.
- 2026-12-23T09:11Z Found another cause under the slow readings: the check has not been timing a glide's hold.
  - The list stands about 1,986 points from its top when the flick comes, and the flick alone moves it 2,880 points toward the top. It runs past the end and springs back.
  - The renderer holds the bar 0.7 s after a glide, but 0.55 s after a spring back. The fade then needs about 0.07 s to be seen. That makes 0.62 s, the middle of the kept readings (0.595 to 0.726 s).
  - The lean named in the task is real too, and can go either way by the time of one round of readings.
  - This is from the code and the figures of a kept run. The proof measures the old flick as well, to confirm it.
  - Written on kit/t698-glide-hold (6a6844b9), nothing run yet:
  - The flick is a slower one from the list's far end, and a glide that ends at an end of the list fails the check.
  - The offset is read until it is still, then only pictures are taken. The verdict takes the least and the most those readings leave. If they are too far apart to tell a hold 0.3 s off, it tries again, up to three times, and then says UNJUDGED.
  - Read for the same lean and corrected: shown-at-first-event, holds-then-fades, fades-after-pointer-leaves and holds-from-lift. Each could count a slow picture against the bar.
  - Read and left: shrinks-past-an-end and bounce.always need several pictures within about half a second, so a very slow machine could fail them; that is no lean.
  - The proof job goes in line when T691's has ended: one job at a time.
- 2026-12-23T09:18Z A second reading for the record, 2026-12-23: the rerun of the failed job passed at 0.549 s, still far under the 0.7 s it asks for. It agrees with the cause found: the check times the bar after a spring-back, not after a glide.
- 2026-12-23T09:40Z The proof is in line on the remote build machine, place 11 of 12: waiting on the machine.
  - It runs the scroll bar's checks on all processors and on 2, the glide's verdict ten times on 2, the old flick timed for comparison, and two builds with a wrong hold (0.4 s and 1.0 s), which must fail.
