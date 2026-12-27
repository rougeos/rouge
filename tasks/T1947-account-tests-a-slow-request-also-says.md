---
id: T1947
title: Account tests: a slow request also says what the disk did
status: in-progress
owner: T1946's agent
area: os
created: 2026-12-27
updated: 2026-12-27T05:43Z
---

## Goal

The accounts tests hold each request to a time limit. Beside a slow one they say how fast the machine computes, and nothing about its disk.

On 2026-12-27 a sign-out took 14.3 s in one run: giving back the space got no answer from the file system for 10 s, was stopped as designed, and ended 4 s later. A password change 15 s after it was slow too. Everything before and after was as usual.

That reads like a disk that stood still for half a minute, but the report cannot show it. The person would not have waited: the sign-in screen was up 0.1 s after the sign-out began.

The limits stay as they are. A slow request stays red; the report then also says what the disk did.

## Done when

- [ ] Beside each slow request the report gives the slowest small write to the test machine's disk in the same seconds
- [x] A trial with a disk slowed on purpose shows it

## Log

- 2026-12-27T05:28Z assigned: T1946's agent
- 2026-12-27T05:30Z started
- 2026-12-27T05:30Z Started: a probe on the runner in request_times.py, the guest's clock matched to the runner's at each reading of the log
- 2026-12-27T05:31Z Trial on a small ext4 frozen for 6 s: beside a 7.0 s request the report said 5.956 s as the slowest small write; a quiet moment 5 s later said 0.000 s. Unit tests pass (132).
- 2026-12-27T05:31Z checked: A trial with a disk slowed on purpose shows it
- 2026-12-27T05:43Z Pushed; run 52064355856
