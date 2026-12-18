---
id: T190
title: Canvas: the first switch to a code example entry is late (main's conformance fails now and then)
status: in-progress
owner: canvas agent
area: kit
created: 2026-12-18
updated: 2026-12-18T10:12Z
---

## Goal

Main's run 50269128083 (a451ef62, 2026-12-18) failed its arm64 conformance job on canvas.switch: switching to the code example entry SmallApp took 6.49 frames in round 1 (76 switches, median 1.9 frames), on a runner with 3.9 of 4 cores free. The same check has failed on x86_64 since the morning on another code example entry (LongLists: worst 6.2 and 6.5 frames, runs 50258584269 and 50265376461), where it does not fail the run. Each branch's own run passed it on arm64, so it is at the edge, and main goes red when it falls on the wrong side. The code example entries are the slow ones: each draws two long colored listings.

## Done when

- [ ] Measured: what the first switch to a code example entry spends its time on (the script's work, the commit, layout, text shaping, the first frame), on arm64 and x86_64, against an ordinary entry
- [ ] The switch to a code example entry is inside the check's limit with room to spare on both architectures, by making it cheaper (not by loosening the limit, unless the measurement shows the limit is wrong for a first visit, said with the numbers)
- [ ] Twenty runs of the check in a row on each architecture without a late switch; the workflow run read by the coordinator; landed on main

## Log

- 2026-12-18T10:12Z started
