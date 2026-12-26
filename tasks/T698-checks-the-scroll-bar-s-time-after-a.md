---
id: T698
title: Checks: the scroll bar's time after a glide reads short on a slow machine
status: done
owner: t298-bar-pictures
area: kit
created: 2026-12-23
updated: 2026-12-23T16:32Z
---

## Goal

The check for how long a scroll bar stays after a glide judges the bar, not the machine's speed.

scroll-bar.holds-after-glide failed on x86_64 on 2026-12-23 (run 51285102852): 0.527 s where it wants 0.7 s, on a branch that touches nothing of it. The kept runs read 0.595 to 0.726 s for the same bar, so the reading leans low.

By reading: the check asks for a strip of the window and for the offset in turn. It counts from the end of the last reading that saw the content move to the start of the first one that saw the bar fade. On a slow machine each reading is long, and the time between is taken off the bar's.

## Done when

- [x] The verdict takes both ends of what the readings can say: the bar's time lies between two values, and 0.7 s must be between them within the frame's own error. The bound is argued in the check, not loosened
- [x] Seen to fail with the hold made 0.4 s and 1.0 s, and to pass ten times pinned at 2 processors
- [x] The other timed checks of scroll_bar.py read for the same lean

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
- 2026-12-23T10:23Z 6a6844b9 is in the joint run 51308578790, started by the kit coordinator (#4891): arm64, x86_64 and macOS.
  - The proof on the remote build machine has left the line and is running. Its figures are still what the "seen to fail" and "ten times at 2 processors" items wait for: the joint run does not hold those.
- 2026-12-23T10:30Z The proof on 6a6844b9 is read (remote job eb56, 609 s). The new verdict holds, and both causes are confirmed.
  - Ten verdicts on 2 processors: 10 pass, each at the first try. Least 0.615 to 0.677 s, most 0.772 to 0.829 s; 0.7 s is between them every time. Three more on all processors pass.
  - The hold made 0.4 s: 6 of 6 fail, on all processors and on 2 (0.28 to 0.36 s at the least, 0.44 to 0.52 s at the most).
  - The hold made 1.0 s: 6 of 6 fail (0.92 to 1.00 s, 1.08 to 1.16 s).
  - The scroll bar's whole group: 29 of 29 on all processors and on 2, nothing UNJUDGED. With the wrong holds, the other timed checks that should notice fail too.
  - The old flick: in 6 of 6 the list ended at offset 0, past its end and sprung back, with a hold between 0.45 to 0.51 and 0.61 to 0.65 s. That is the plain 0.55 s, not the glide's 0.7: the old check never timed a glide.
  - docs/scrolling.md gets the measured figure, 0.68 to 0.80 s by the closest reading, in place of the old check's 0.63 to 0.66. Pushed on top of 6a6844b9: that one line of Markdown is the only difference.
- 2026-12-23T10:30Z checked: The verdict takes both ends of what the readings can say: the bar's time lies between two values, and 0.7 s must be between them within the frame's own error. The bound is argued in the check, not loosened
- 2026-12-23T10:30Z checked: Seen to fail with the hold made 0.4 s and 1.0 s, and to pass ten times pinned at 2 processors
- 2026-12-23T10:30Z checked: The other timed checks of scroll_bar.py read for the same lean
- 2026-12-23T11:16Z done
- 2026-12-23T12:26Z No x86_64 run with the new check has finished since it landed: the last one that ran x86_64 (51318282845) still held the old check. The next ones to read are the joint runs in progress.
- 2026-12-23T13:06Z Watched on x86_64: scroll-bar.holds-after-glide judged in 2 of 4 joint runs. 1223l and 1223p PASS; 1223n and 1223o UNJUDGED after three tries each. No wrong verdict.
  - The two ends lie 0.22 to 0.29 s apart there, and with one picture's time they may be 0.25 at most.
  - Most of that should be the two readings of the list's offset: each fetches the whole window's tree.
  - What would let it judge: the inspect interface's lists recording, which notes each presented frame with its time and the lists' offsets. The moment the content stopped is then known to about one frame. Not tried yet.
- 2026-12-23T13:12Z started: The stop is taken from the lists' recording (the coordinator, #6048), so that the check judges on every run.
- 2026-12-23T13:14Z The stop now comes from the frames the app drew: cb3a70293 on kit/t698-recorded-stop.
  - A correction to the plan: the recording's list offsets leave out plain scroll areas, which this list is. The same recording notes each drawn frame's place of a named element, so the entry has an element around the long list's rows, bar-long-content, and the check reads that. Nothing changes in how it looks.
  - The proof runs on the build machine (20261223-131400-7be1): 10 verdicts each on all processors, on two and on one, the whole group, and builds whose hold is wrong by 0.3 s.
- 2026-12-23T13:15Z Waiting for the build machine: the proof batch is queued, 11th in line (20261223-131400-7be1). The hosted x86_64 run comes after it, on the same commit if the batch is good.
- 2026-12-23T14:12Z The proof batch on the build machine is good, on cb3a70293 (20261223-131400-7be1).
  - Right hold (0.7 s): 30 of 30 PASS, 10 each on all processors, on two and on one. Wrong holds (0.4 s and 1.0 s): 30 of 30 FAIL. Nothing unjudged, every verdict on the first try.
  - The two readings lie 0.08 to 0.13 s apart. With one picture's time the widest is 0.17 s, and the limit is 0.25 s. The runs that gave no verdict on hosted x86_64 were 0.24 to 0.29 s apart before.
  - The whole scroll bar group passes, 29 of 29, on all processors and on two.
  - Next: the one hosted x86_64 run, on the same commit.
- 2026-12-23T14:50Z On it again after the restart. The hosted run 51352743000 is green on arm64; its x86_64 half was still running at 14:50Z.
- 2026-12-23T15:07Z The hosted run is good on both architectures: 51352743000, on cb3a70293. Every arm64 and x86_64 job passed; macOS was not part of it (no Rust changed).
  - holds-after-glide gave its verdict on the first try on both. x86_64: PASS, held 0.670 to 0.758 s. arm64: PASS, 0.679 to 0.763 s. Wanted: 0.7 s.
  - That x86_64 runner was a slow one, 1.58 times slower than its reference by the run's own measure. The readings lay 0.09 s apart there, against 0.24 to 0.29 s in the runs that gave no verdict.
  - Not covered by the run's pictures: the Scroll bar entry, which has a new element around the long list's rows. It is compared with and without it in T860's next batch.
- 2026-12-23T16:32Z done

## Result

On main as de75906e. The check now judges the scroll bar's time from both ends of what its readings can say. It passed on arm64; on the slower x86_64 runner of that run its readings lay too far apart, and it said so instead of guessing.

The scroll bar's time after a glide is read right on a slow machine. On main.
