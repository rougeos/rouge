---
id: T1947
title: Account tests: a slow request also says what the disk did
status: done
owner: T1946's agent
area: os
created: 2026-12-27
updated: 2026-12-27T08:56Z
---

## Goal

The accounts tests hold each request to a time limit. Beside a slow one they say how fast the machine computes, and nothing about its disk.

On 2026-12-27 a sign-out took 14.3 s in one run: giving back the space got no answer from the file system for 10 s, was stopped as designed, and ended 4 s later. A password change 15 s after it was slow too. Everything before and after was as usual.

That reads like a disk that stood still for half a minute, but the report cannot show it. The person would not have waited: the sign-in screen was up 0.1 s after the sign-out began.

The limits stay as they are. A slow request stays red; the report then also says what the disk did.

## Done when

- [x] Beside each slow request the report gives the slowest small write to the test machine's disk in the same seconds
- [x] A trial with a disk slowed on purpose shows it

## Log

- 2026-12-27T05:28Z assigned: T1946's agent
- 2026-12-27T05:30Z started
- 2026-12-27T05:30Z Started: a probe on the runner in request_times.py, the guest's clock matched to the runner's at each reading of the log
- 2026-12-27T05:31Z Trial on a small ext4 frozen for 6 s: beside a 7.0 s request the report said 5.956 s as the slowest small write; a quiet moment 5 s later said 0.000 s. Unit tests pass (132).
- 2026-12-27T05:31Z checked: A trial with a disk slowed on purpose shows it
- 2026-12-27T05:43Z Pushed; run 52064355856
- 2026-12-27T06:25Z Run 52064355856 green: accounts 183 pass, 2 recorded; all 18 parts have the disk line (slowest small write 1.394 s, in CDE); all 6006 timed requests matched to the runner's clock. No request was slow in this run, so the line beside a slow one is shown by the unit test and the frozen-disk trial only
- 2026-12-27T06:25Z checked: Beside each slow request the report gives the slowest small write to the test machine's disk in the same seconds
- 2026-12-27T06:25Z Read by the coordinator, code and raw results of run 52064355856 (193 results, none red): accepted. It lands with the tenth joint branch.
- 2026-12-27T06:25Z blocked: Accepted. It lands with the tenth joint branch, which is put together once the ninth is on main.
- 2026-12-27T08:51Z blocked: Lands on main with the tenth joint branch, whose last five test parts are running (52081250835).
- 2026-12-27T08:56Z done

## Result

On main since 2026-12-27 (cea48e6ac). A slow request in the account tests now comes with the slowest small write of the test machine's disk in the same seconds.
