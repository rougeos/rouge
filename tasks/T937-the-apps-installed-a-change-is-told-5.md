---
id: T937
title: The apps installed: a change is told 5 seconds late, once, on x86_64
status: done
owner: t251-fonts
area: kit
created: 2026-12-23
updated: 2026-12-23T19:34Z
---

## Goal

The list of installed apps hears of a change at once, also when one of its folders has stopped answering.

On x86_64, in run 51380399829 of 2026-12-23, the names of the other folders came 5.00 s after a change instead of 0.1 s: that is the slow look every few seconds, not the notice of the change. Three lines beside it failed with it. On arm64 the same checks passed, and they passed on x86_64 before.

Either a change is lost when it comes at a certain moment, which a person would see as an app missing from the bar for some seconds, or the check starts its change too early. Which of the two is the first thing to find out.

## Done when

- [x] The cause is named, seen in a trace and not only argued
- [x] Repaired in the product if a change can be lost, with a check that fails without it; in the check if not
- [x] 50 repeats on x86_64 with a loaded machine, none failed

## Log

- 2026-12-23T17:22Z started: Reading the apps source and the failed run's log first: which of the two it is.
- 2026-12-23T17:24Z First finding, by reading: it is the check, and it fails on x86_64 every time.
  - On x86_64 the helper's library opens a file with the old `open` call; the check's watcher (`tests/calls.py`) knows `openat` only. So it never held the folder that should be stuck, and did not see two files opened.
  - The 5.00 s is the check's own timeout, not the slow look. The failed run's last value holds the names of the folder that should not have answered.
  - T613's log names only aarch64 runs.
  - A repair is on `kit/t937-apps-check` (b6c9543a2). A hosted x86_64 job (gh-51393818575) proves or refutes this, with a trace, and looks for a lost change in the product under load.
- 2026-12-23T17:35Z The cause so far is in the check, and it is the same on every x86_64 run, loaded or not.
  - The check holds the call that opens a folder, to play a folder that stops answering. On x86_64 the helper's library opens files with the old call `open` (number 2); the check only watched `openat`. So the folder was never held, the helper read it, and the four lines failed.
  - Hosted x86_64, main's check: failed 6 times of 6 with the same four lines, without load (gh-51393818575, gh-51394474350).
  - The repaired check (b6c9543a2): the stuck and hostile cases passed 3 times of 3 without load; the whole check passed twice side by side with 8 busy loops on 4 processors.
  - Not shown yet: a direct trace of the call, and a hunt for a change that is really lost in the helper. My first scripts for both never ran (importing the check runs its cases and exits). Both are running now, with 50 repeats under load on x86_64 and three on arm64.
- 2026-12-23T17:42Z The cause is seen in a trace now, and arm64 passes.
  - Trace on hosted x86_64 (gh-51395904118): the helper opens `sites.desktop` twice, both with call 2 (`open`); only the folder's listing goes through call 257 (`openat`), the one main's check watched.
  - arm64 (gh-51396079799): the whole repaired check three times, 126 lines passed, none failed.
  - The random hunt found no change lost in the helper: 5,199 changes in 2,074 rounds, with 6 busy loops on 4 processors. That is weak evidence: a helper with a fault put in on purpose (the folder watched after it is read) lost only 1 in 2,075 rounds.
  - So I started an aimed one (gh-51397480710): the change is made exactly before each call of a pass, one call after the other, for eight kinds of change, with the faulty helper beside it to show that the hunt finds such a fault.
- 2026-12-23T18:01Z 50 repeats of the whole repaired check on x86_64, 8 busy loops, two at a time: T937's four lines passed in all 50. But only 25 of the 50 passed whole.
  - On one runner (gh-51395924356) 25 of 25 passed, 1,050 lines and no failure.
  - On the other (gh-51395947727) 25 of 25 failed, each with the same three other lines: `says-what-it-passed-over-once`, `its-error-output-gone` and `500-apps-and-one-more` (1.13 to 1.15 s, where the check allows 1 s).
  - So "50 repeats, none failed" is not met. What differs between the two machines is not known yet: my output did not say which processor each had.
  - Being measured now on four runners, with and without load: the processor, what a pass costs, and whether the change is told late or never.
- 2026-12-23T18:04Z The aimed hunt (gh-51397480710, x86_64): a change made exactly before each call that a folder's thread makes in a pass.
  - It finds such faults: the helper with the fault put in on purpose lost 262 changes of the kinds covered.
  - The real helper lost none in five kinds, each before every call of the pass: a file replaced, written in place and added, the folder replaced, the folder gone and back. The same with another folder that never answers.
  - Two kinds were covered only in part (a file removed, a file in a folder of it): my script stopped waiting for the pass after 1 s.
  - One kind tested nothing: the folder's parent renamed. The watch does not see that, as the helper's source says; the folder is read again every five minutes for it. That change was not told within 3 s, in any of the three helpers.
  - Those three run again, corrected.
- 2026-12-23T18:07Z The other three lines: the change is told late, not lost, and the check's time limits were too short for a slow processor.
  - Measured on four runners with four kinds of processor, with and without load: all 64 changes were told, each after about 80 times what a pass cost the folder's thread. That is the helper's own rule: its threads keep to a tenth of a core together, so they rest for what they did.
  - A folder of 19,000 files: 1.4 to 3.4 s without load, 2.0 to 4.4 s with 8 busy loops. 500 apps: 0.3 to 0.8 s, and 0.5 to 1.1 s.
  - The runner that failed 25 of 25 spent 23 ms on the 500 apps' change, the four measured 8 to 16 ms. So it was slower; which processor it had is not known, and none of the four failed.
  - 83625a8cf corrects the limits in `apps.py`. The 19,000 files: 20 s to be told, as that line asks whether and not how soon. 500 apps: 1 s as before, or the rest the first reading is worth where that is more, never over 3 s.
  - Being checked: the old and the new limits against a helper made slower on purpose, the new ones against a helper that rests four times too long (must fail), and 50 new repeats on five runners.
- 2026-12-23T18:08Z The aimed hunt is complete (gh-51401904247, x86_64): the helper loses no change in any of eight kinds, made before each call of a pass, also with another folder that never answers.
  - The three kinds run again: a file removed (46 calls), a file in a folder of it (39), the folder and its parent gone and back (10). None lost; told after 0.22 s at most. The helper with the fault put in on purpose lost 30 of the same 98 changes.
  - So nothing is repaired in the helper: the repair is the check's.
  - What stays as it was, by the helper's own description: a folder above the watched one renamed is only seen at the reading every five minutes.
- 2026-12-23T18:08Z checked: The cause is named, seen in a trace and not only argued
- 2026-12-23T18:19Z 50 repeats of the whole check on x86_64 with 8 busy loops, two at a time, none failed: 2,100 lines passed on five runners with four kinds of processor (gh-51402460105, gh-51402476172, gh-51402499526, gh-51402514759, gh-51402534783).
  - One of the five was as slow as the runner that failed 25 of 25 (AMD EPYC 7763): 23 ms of a core, the 500 apps' change told after 1.10 to 1.14 s. The old limit of 1 s would have failed all ten there.
  - The limits against helpers changed on purpose (gh-51402442007). A helper built without optimization, slower but right: 1.8 s, failed by the old limit, passed by the new. A helper that rests four times too long: failed by both, by the new one in `500-apps-and-one-more` only.
  - What the new limits no longer notice: a change in the folder of 19,000 files told after 5 to 20 s. That line asks whether it is told.
  - Ready to land: kit/t937-apps-check at 90ce850c1, main merged, two files under kit/system/tests. Not run since the merge, nor on arm64 since the limits changed (arm64 passed three times on b6c9543a2).
- 2026-12-23T18:19Z checked: Repaired in the product if a change can be lost, with a check that fails without it; in the check if not
- 2026-12-23T18:19Z checked: 50 repeats on x86_64 with a loaded machine, none failed
- 2026-12-23T18:42Z The coordinator accepts that a newly installed app is named about a second late on a slow machine with 500 apps (message #7736). Nothing is changed in the helper.
  - The repaired check is in tree C; its lines are read when that run ends (51407557066).
- 2026-12-23T18:49Z Tree B's run on x86_64 (51398035679, unit-pictures), without the repair, failed on the lines this task repairs and no other: the four of the folder that was never held, and `500-apps-and-one-more` at 1.10 s with 24 ms of a core, the slow kind of processor. The repair is in tree C.
- 2026-12-23T19:33Z Tree C's full run is green, read line by line: run 51407557066 on 3703f545c.
  - All 56 lines of the installed apps' check pass on arm64 and on x86_64, none failed or unjudged. The check held the folder it meant to on both.
  - One more app among 500 was told after 471 ms on arm64 (1397 allowed) and 836 ms on x86_64 (1751 allowed).
  - The check in that tree also holds the icons of T869, joined with this repair.
- 2026-12-23T19:34Z done

## Result

On main in 42a16d84f. The check now judges the helper on x86_64 too: all 56 lines pass there and on arm64 (kit run 51407557066).
