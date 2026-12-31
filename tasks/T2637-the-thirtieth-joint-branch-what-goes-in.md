---
id: T2637
title: The thirtieth joint branch: what goes in, its run and its landing
status: done
owner: os-coordinator
area: os
created: 2026-12-29
updated: 2026-12-30T07:04Z
---

## Goal

What goes into the thirtieth image, in order, and what its full run has to show before it lands on main.

It comes after the twenty-ninth (T2622). Its pieces so far:

- the first half of an administrator's way back to the computer's own area (T2362)
- one start entry that cannot be read no longer keeps updates away (T2626)
- external disks are safe to pull out a few seconds after writing (T2305)
- our start-up keys beside Windows (T2625)
- the question before an app waits for other computers (T2334)
- the desktop's next version, as Kit names it

## Log

- 2026-12-29T18:56Z The service of T2334 is in. Left for this image: the desktop's 75th version, and image 29 on main.
- 2026-12-29T19:42Z Coordinator: the desktop's 75th build is in the branch, with the newest main. Sources check, both processors' builds resolved, services and licenses: all pass. It waits for image 29 on main, then its full run starts.
- 2026-12-30T02:23Z Image 30's run (52635974972) is red. Two faults of the system: the web engine did not compile with the newer desktop (repaired with a commit of the framework's), and an app could have had the name by which the compositor answers screen readers (now reserved).
  - One fault of a test (F14, T2688). Five more rows are being read: external disks, Bluetooth twice, answers, microphone and the artwork of a song.
- 2026-12-30T03:06Z The second full run is going: 52668129592. All nine red rows have their cause. Two were faults of the system and are repaired; five were tests that asked for the old behavior, or that waited for a word that does not come twice. The two Bluetooth rows did not fail again so far; they now write down what happened if they do.
- 2026-12-30T04:22Z started
- 2026-12-30T04:22Z done
- 2026-12-30T07:04Z Image 30: main's full run is green (52678060214) and the image is published. The test PC took it as an ordinary update: 269 MB downloaded, back after 56 seconds, no service failed, the desktop looked at. Its desktop is the 75th.

## Result

On main as c27f2ded9c (2026-12-30 04:20Z), with a green full run of all 73 jobs. The coordinators of the desktop, the apps and the Mac work were told of the new interface words before. main's own run publishes it.
