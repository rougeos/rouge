---
id: T3180
title: Checks: a picture that was not steady after New Folder, once
status: queued
owner: kit-coordinator
area: kit
created: 2027-01-02
updated: 2027-01-02T01:35Z
---

## Goal

In Desktop 96's whole run one check of 25,683 was red, on x86_64 (run 53222985664, behaviour-1): settled.files.new-folder, in the prototype of Files.

After New Folder the window stood for at least 0.4 s in a state that was neither the one before nor the one at the end: 5,439 pixels, in a region from 648, 49 to 977, 532.

It did not come again in 40 repeats on 96 and 40 on main, nor in twelve whole runs before. 96 changes nothing that this window draws. The pictures were not kept, so the cause is not known.

## Done when

- [ ] The check keeps its pictures with the run's files when it is red
- [ ] The cause is known, or the check has been green for 50 runs on both processors
