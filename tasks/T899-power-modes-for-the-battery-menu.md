---
id: T899
title: Power modes for the battery menu
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-23
updated: 2026-12-23T23:49Z
parent: T197
---

## Goal

The battery menu's power modes: a service of the image that sets the processor's mode, asked for by the person in front (T197, step 6). power-profiles-daemon is the candidate: it is not in freedesktop-sdk, so it is an element of ours.

## Done when

- [ ] The chosen mode reaches the processor on the lab machine
- [ ] A person in the background is refused

## Log

- 2026-12-23T16:14Z OS coordinator: comes before T897 now, because it needs no answer of the owner's. The same agent takes it as soon as T896 only waits.
  - The mode is not remembered over a restart for now: whether it should be is one of the later questions of T197.
- 2026-12-23T16:27Z Taken by the agent of T896 and T897, after T896's push. First the reading, before any build: which kernel files the daemon drives, and what a caller reads on a machine that has none.
- 2026-12-23T16:27Z started
- 2026-12-23T16:51Z The shape is settled, after trials in a VM. Branch base/power-modes, not pushed yet.
  - The daemon is started by systemd, and only where the kernel offers something to drive: the processor's energy preference, its older form on Intel, or the firmware's platform profile.
  - The bus does not start it. On a machine with nothing to drive its name does not exist, and a question fails in 2 ms (20 of 20).
  - Why not a condition with a start by the bus: the caller then waits 25 s. Why not the daemon alone: it answers "balanced" with an empty list and leaves.
  - With a driver (a mocked processor): it is ordered before anybody can sign in, and the first question right after its start got the three modes, 60 of 60.
  - The person in front changes the mode and the kernel's file shows it. Another account, and a session put in the background, are refused. A sandboxed app has no system bus.
  - Holds are refused by the bus for everybody: nothing of ours uses them.
  - A platform profile that appears late (its driver is loaded by udev) starts the daemon again, and the mode is kept. Shown with another device in its place: no machine of ours has such a profile.
- 2026-12-23T17:00Z OS coordinator: read whole and accepted (6bf8b8205). It lands after T896: the selective run first, then one full run.
  - Still open: its cost at start-up, and a real processor, which I try on the lab PC once it is in the development image.
- 2026-12-23T17:02Z The coordinator has read 6bf8b8205 and accepts it. The selective run of the branch goes (G7's group only).
  - In a local commit, pushed with the next run: the test is G15 (G14 is T882's), and the page says what the daemon costs a start: about 80 ms, 100 ms with nothing in the caches, beside the machine area's 296 ms that a sign-in waits for anyway.
- 2026-12-23T17:31Z The selective run 51388618222 is green: the power modes' test passes all its checks in the TEST image on x86_64, in 10 s, and so does the rest of G7's session. (That run still calls it G14.)
  - Next, once T896 is on main: merge main, then the full run.
- 2026-12-23T23:33Z main is merged into the branch (T896, the desktop's pin and the two services are in it). Three files had lines added by both sides; both are kept, and this test is G15.
  - Checked before the push: every element is in a list, every test has its group, and only the TEST image's stack holds the element, not the product's.
  - The full run, all jobs, is 51464263824 at 9aeacc387.
- 2026-12-23T23:43Z Both outside readings are done and judged against the sources. The promise on who may change the mode holds. To repair before the merge:
  - a daemon that hangs can hold a sign-in for longer than the 5 s we say
  - a daemon that keeps hanging is started again for ever
  - one setting we do not offer can still be changed by the person in front
  - a check in the test passes for the wrong reason, and two comments are wrong
- 2026-12-23T23:49Z The coordinator has read the merge; two outside reviews are done. Their repairs are being written, each to be tried in a VM: how long a daemon that hangs can hold a sign-in, when it stops being tried, what the unit may write and see, one setting that Rouge does not offer, and a stricter check in the test.
  - Run 51464263824 goes on and is read first. The repairs come with one more full run.
