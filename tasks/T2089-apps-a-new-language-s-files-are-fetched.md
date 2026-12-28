---
id: T2089
title: Apps: a new language's files are fetched when the person changes the language
status: done
owner: t172-languages
area: os
created: 2026-12-27
updated: 2026-12-27T18:37Z
parent: T172
---

## Goal

When a person changes their language, or later their list of languages or their region (T172), the installed apps get that language's files at once and not only with their next daily update.

Without it an app can fall back to plain English as a whole after the next sign-in. That was seen with GNOME's Calculator: words in German, formats of French Switzerland, French never fetched, and the whole app was in English.

The apps service does it: it notices the change in the person's own account list, adds the languages to Flatpak's setting and fetches them. A connection that costs money waits, as the updates do.

It lands before the region setting or together with it.

## Done when

- [x] After a change of the language in the account's record, an installed app gets that language's files without waiting for the daily update; a test on an image shows it, red without the change
- [x] On a connection that costs money, and without a network, it waits and is done later; nothing else of the app service waits for it
- [x] What it costs in disk and time for ten apps is measured and written down

## Log

- 2026-12-27T14:30Z assigned: t172-languages
- 2026-12-27T14:30Z started
- 2026-12-27T14:37Z Design, and the code is written (not yet compiled: the build waits for the shared lock).
  - The service watches the person's own row in the accounts' list (inotify, no polling).
  - A new language is added to Flatpak's own setting for extra languages; what the person set there themselves stays.
  - The daily round is made due at once, by its own rules. Where they say no it stays due, over a restart too.
- 2026-12-27T14:55Z The service's own tests are green (121), the new ones among them, run in a test machine on the image's own Flatpak library.
  - F28 is written into F14's guest script. It runs now against the image's unchanged service, where it must be red.
- 2026-12-27T15:06Z Committed and pushed to base/languages-fetch; the full run has begun.
  - F28 in a test machine: red with the image's service (nothing after 60 s), green with the change (1.7 s, a small made-up source).
  - Four other checks of F14 fail in that machine, with the unchanged service too: its network answers at once where the test needs a silent one. The run on GitHub judges them.
  - Next: what ten real apps cost.
- 2026-12-27T15:11Z Correction on the four other checks of F14: they failed because a first, broken start of the test had left Flathub's name turned away in that machine, not because of its network.
  - Repeated without that: 81 checks. Two fail because the machine has a real network behind Flathub, one because I had stopped the service.
  - One is a race in the test itself, once in four runs of mine: a call made right after the kill can still reach the dying process (connection reset).
- 2026-12-27T15:19Z Ten real apps (6.2 GB with their runtimes), written into os/docs/apps-service.md:
  - French added to English: 18 s, 9 MB downloaded, 27 MB on the disk.
  - Chinese on top: 16 s, 14 MB, 43 MB.
  - All 15 translations had the new language after it. After the next start of the machine the session was in Chinese, with the files there already.
  - The test machine is stopped and removed.
- 2026-12-27T15:57Z The full run (52127491934) has ended with three red checks. F28 and all 79 checks of F14 are green.
  - NW4: the test's own fault, as in the fonts' run.
  - PT-IC: one start took 18.65 s, the limit is 18 s, on a machine 1.2 times slower than usual.
  - G20: "a session in front whose class cannot be asked is not come over" was false. Not explained yet; that job runs once more.
- 2026-12-27T16:00Z The two reds of run 52127491934 that were still open are read.
  - The slow start (18.65 s, limit 18) is the fifth start of the installer's test machine. 8.15 s of it are one silence, from 5.84 to 14.00 s, right after the switch to the real root and before the first unit starts. The other 15 starts in this run and the run before take 0.4 to 0.9 s there. What follows took 4.6 s in both runs.
  - The cause is not proven: the report has nothing on the runner's disk. This start follows the test's copy of an installed disk, so a busy disk is likely.
  - The change of this task adds nothing to that stretch: no unit, no generator, and its service belongs to a signed-in person.
  - The kill check has a race in the test: a call sent at once can still reach the dying process. A stand-in service shows the same 2 times in 150, and 0 in 150 once the process is gone. The test now waits for that.
  - A start over its limit now says where its console stood still and what the disk did. 137 tests of the harness pass; the changed checks have not run on GitHub yet. Pushed without a run.
- 2026-12-27T16:05Z Commit 04efe4a8d: the test's note in the CI document. Run 52134381411 has the updates and accounts parts only, to see the changed checks before the thirteenth joint branch takes the branch.
- 2026-12-27T16:50Z Run 52134381411 (updates and accounts parts) is green: every job that ran, PT-IC and the kill check among them.
  - The silence after the switch to the real root is there again: 5.4 s in the installer machine's fourth start (14.5 s in all, limit 18). The other seven starts show none of a second there.
  - Both long ones come right after the test cut the power and copied the disk of an installation. The disk's slowest small write in the part took 2.4 s, the middle one under 1 ms. When that write was is not in the report.
  - So the test's own copy is the likely load. Proposed: write the copy out before the machine starts again. Not done.
- 2026-12-27T17:00Z The copy of a cut disk is now written out before the installer's machine starts again: a commit of its own on base/languages-account, not pushed yet; it goes with what the outside readings bring.
- 2026-12-27T17:52Z blocked: Built and accepted; waits for the thirteenth joint branch (run 52138384319) to land.
- 2026-12-27T18:26Z The commit that writes the copy out before the start (c8cefe4da) is pushed with base/languages-account.
- 2026-12-27T18:37Z checked: After a change of the language in the account's record, an installed app gets that language's files without waiting for the daily update; a test on an image shows it, red without the change
- 2026-12-27T18:37Z checked: On a connection that costs money, and without a network, it waits and is done later; nothing else of the app service waits for it
- 2026-12-27T18:37Z checked: What it costs in disk and time for ten apps is measured and written down
- 2026-12-27T18:37Z done

## Result

Lands with the thirteenth joint branch. Its full run, 52138384319, is green: 63 jobs, 407 tests, 402 passed and 5 that only record.
