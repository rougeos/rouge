---
id: T2482
title: Computer's settings: a comparison that once never ended in a test
status: done
owner: t2386-drawn-icons
area: kit
created: 2026-12-28
updated: 2026-12-29T00:03Z
---

## Goal

Once, on a busy Mac, the test "after unknown, one comparison at the end finds a call that came late" (kit/packages/system/test/computer.test.mjs) waited its whole 60 seconds. Then it passed 26 times of 26, and the whole suite twice.

If the wait is in the code and not in the test, Settings could show a change as under way and never come back from it.

## Done when

- [x] It is known, by reading or by a trial that slows the right step, whether the wait that never ended is the test's or the code's
- [x] It is repaired where it is, with the case seen to fail first

## Log

- 2026-12-28T21:25Z started: Reading first, while T2466's last two jobs run.
- 2026-12-28T21:27Z Read, and the step slowed on purpose. The wait is the test's stand-in's, not the code's, so far as shown; why it was missed on that Mac is still to be seen.
  - Who waits for whom: the test writes "the first call takes effect after all" into a file, with no write from the app after it. The stand-in for the helper (fakeComputerHelper.mjs) hears of the file only by a watch of its folder. If that one event does not come, nobody looks again, and the test waits its 60 s. Every other step is followed by a write, before which the stand-in reads the file.
  - Slowed: with the stand-in's watch begun 0.6 s late, "it did not come" at that very line, and in "a late value that is the chosen one is saved", the other test with nothing after it. The other six pass.
  - A person in Settings, by reading: this stand-in is not in the product. The real helper ends every write by a time of its own: 120 s for a call, 3 s for the list to show it, 30 s behind a call with no answer. If the helper ends, the app ends the write as unknown.
  - Its watch of the list is set before each reading, and an overflow counts as news (storage.rs, `Watch`), so a change is not lost there.
  - The repair is written and not pushed: the stand-in looks at its file every 20 ms instead. Next, on a hosted Mac under load: whether a watch does miss a change there, and the test before and after.
- 2026-12-28T21:37Z On a hosted Mac under load (gh-52389851484), a change made right after `fs.watch` returned was never told 65 times of 180. 20 ms and 60 ms after it, 0 of 180 each. So such a watch does lose a change for good, but only one that comes at once.
  - The part of that job that ran the test itself counted nothing (the output's form was another), so it says nothing about the test.
  - Running: gh-52390825059, the same with 0, 3, 6, 10 and 15 ms, and the three tests 320 times before the repair and 320 times after it, with a count that is checked first.
- 2026-12-28T22:26Z Handed in: kit/t2482-computer at ae65fc751, one file (the test's stand-in, src/fakeComputerHelper.mjs).
  - What it was: the test's, not the code's. The stand-in heard of a later change to its plan only through a watch of its folder, and nobody asked again when a change was missed.
  - Shown on a hosted Mac under load (gh-52390825059): a change made 0, 3, 6 and 10 ms after the watch began was never told 55, 12, 7 and 4 times of 180. At 15 ms, 0 of 180. In the test that change comes 10 to 40 ms after it, measured here in 5 runs.
  - Not shown: the hang itself in the test as it is. 320 runs of it before the repair, under the same load, were all green. That job then ended at its time limit, so the 320 runs after the repair were not made.
  - The case was seen to fail with the watch begun 0.6 s late on purpose: red at the very line. The new stand-in has no watch: it looks at its plan every 20 ms.
  - Run on the repair: computer.test.mjs 8 of 8, three times, on this Mac. Not run: the rest of the suite.
  - Settings: by reading, nobody can meet it there. The real helper ends each write by a time of its own, and does not use this watch.
- 2026-12-28T22:26Z checked: It is known, by reading or by a trial that slows the right step, whether the wait that never ended is the test's or the code's
- 2026-12-28T22:26Z checked: It is repaired where it is, with the case seen to fail first
- 2026-12-28T22:28Z On the tree of the 67th build (ae65fc751), read by the coordinator.
- 2026-12-28T23:09Z In the 67th's joint tree (kit/joint-67), whose whole runs are going; closed once it is on main.
- 2026-12-29T00:03Z done

## Result

On main with the sixty-seventh build (d3b0f05777). The wait that never ended was the test's, on a busy Mac. It is repaired there.
