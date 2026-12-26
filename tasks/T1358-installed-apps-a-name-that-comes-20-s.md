---
id: T1358
title: Installed apps: a name that comes 20 s late while a folder is written to without end
status: done
owner: t1358-names-late
area: kit
created: 2026-12-24
updated: 2026-12-24T18:41Z
parent: T1022
---

## Goal

The system helper's check `apps.written-to-without-end` fails now and then.

It writes one file in an apps' folder again and again, and asks that a new app beside it still gets its name in good time. Usually the last name comes 2 to 5 s after the writing ends.

Seen to fail:

- once on x86_64, in the run before the ninth build landed (51544126181): the last name came 20.0 s after, with 5 changes beside it told in 3.7 s at most;
- once on arm64, in a trial of T1247 with other checks at work beside it.

It passed in every other run read since, on both processors.

What to find out: whether the name was really that late, or never came and 20 s is only where the check stops waiting. If a name can stay missing until something else changes, a person sees an app without its name in the launcher and the menu bar. That would be a fault of ours, not of the check.

## Done when

- [x] What delays the name is found and shown by a measurement, not by a guess
- [x] If the reader is at fault it is repaired; if the check is, its bound is argued
- [x] The check passes 100 times in a row on both processors, beside the other helper checks
- [x] Without the repair the same rounds are red

## Log

- 2026-12-24T09:20Z assigned: t1358-names-late
- 2026-12-24T09:22Z started
- 2026-12-24T09:24Z The failing run printed 'not right in 20 s: null': no line at all came in the 20 s, so it is not a slow line.
  - Trial on the branch: a trace of each pass of the folder reader, and without_end in three streams for 36 min, on two arm64 and two x86_64 hosted runners (51554914226, 51554928620 are the x86_64 ones).
- 2026-12-24T10:04Z Cause found, and it is the check's: the name was told before the writer was counted as stopped.
  - 1231 rounds of without_end in the trial (three streams on a runner), 1 failed (arm64, 51554978449), with the same 'not right in 20 s: null'.
  - Its trace: the pass at 2311.673 read 'Churn 53697', the line went out at .706, the writer was stopped at .737, and its last write was 53697. The file on disk holds it too.
  - The check then waits for another line with that name. None comes, as nothing changed: 0 lines in 120 s, every folder thread asleep in poll.
  - So the name was neither lost nor late. The helper is right.
  - Waiting for the coordinator's word before changing the check.
- 2026-12-24T10:30Z Cause: the check's. The helper had already told the last name before the writer was stopped, and the check waited for a second line with it. Repair on kit/t1358-names-late-check (30e3a75f8): the names already told count; else the same 20 s.
  - Runs 51562011862 (arm64) and 51562038460 (x86_64): without_end 100 of 100 on each with the other helper checks looping beside; run.sh 421 pass, 0 fail on each. The fault rounds are running again (51566057711; the first try had a broken trial script).
- 2026-12-24T18:02Z Fault rounds, run 51566057711 (arm64), 10 each: the old check with the last name told before the stop 0 pass 10 fail; the new check 10 pass 0 fail; the new check against a helper that drops its last reading 0 pass 10 fail. Head 30e3a75f8, ready to land.
- 2026-12-24T18:02Z checked: What delays the name is found and shown by a measurement, not by a guess
- 2026-12-24T18:02Z checked: If the reader is at fault it is repaired; if the check is, its bound is argued
- 2026-12-24T18:02Z checked: The check passes 100 times in a row on both processors, beside the other helper checks
- 2026-12-24T18:02Z checked: Without the repair the same rounds are red
- 2026-12-24T18:41Z done

## Result

On main in 2152eddce: the check was at fault, not the reader: it asked for a name that had been told a moment before; kit run 51640389189 on arm64 and macOS, desktop run 51640394019 on both processor types, and desktop run 51643588724 on the tree that landed, read job by job (the kit run's x86_64 jobs were still running then).
