---
id: T899
title: Power modes for the battery menu
status: done
owner: os-coordinator
area: os
created: 2026-12-23
updated: 2026-12-24T06:49Z
parent: T197
---

## Goal

The battery menu's power modes: a service of the image that sets the processor's mode, asked for by the person in front (T197, step 6). power-profiles-daemon is the candidate: it is not in freedesktop-sdk, so it is an element of ours.

## Done when

- [x] The chosen mode reaches the processor on the lab machine
- [x] A person in the background is refused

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
- 2026-12-24T00:28Z The repairs are in a local commit, each tried in a VM. Not pushed: run 51464263824 is still going and is read first.
  - A daemon that hangs holds a sign-in for 5.2 s; before the repair it was 95.7 s. It is given up after 20 tries, a little over two minutes.
  - The person in front cannot set the one setting that Rouge does not offer. The unit sees no other process and writes less of the processors' folder.
  - The test passes with its two new checks, and each repair taken away fails its own check and no other.
- 2026-12-24T00:30Z Merged main again (documents, the board and tools.yml only) and pushed once: 52b59b6fc, full run 51473408319.
  - The local checks pass at the merge: own-elements, the groups plan, ci-plan's self-test.
  - Run 51464263824 had no failed job when the push replaced it: both images, the products and the aarch64 lint were green, the tests were still running.
- 2026-12-24T01:20Z Full run 51473408319 at 52b59b6fc is green, 48.6 minutes, and read: G15 and G8 first, then the rest.
  - G15 passes its ten checks in 15 s in the x86_64 image. A daemon that hangs held a sign-in for 5.1 s. The same person in the background is refused.
  - G8 passes.
  - The integrity tests: 53 pass on the TEST image and 8 on the product images; T10, V1, G4 and D2 only record, as before. The accounts and update tests all pass (O27 and F8 only record). Both lints are green.
  - Not shown: a real processor, which the coordinator tries on the lab machine after the landing.
- 2026-12-24T01:21Z checked: A person in the background is refused
- 2026-12-24T01:22Z Landed on main at 745cde586. Left: the real processor, on the lab machine, when it runs an image that has it.
- 2026-12-24T01:23Z Landed by the coordinator at 745cde586. The worktree, its local branch and the trial VM (5.4 GB) are removed.
- 2026-12-24T06:49Z checked: The chosen mode reaches the processor on the lab machine
- 2026-12-24T06:49Z On the lab PC (Intel, intel_pstate, 24 threads), asked for as the signed-in person: power-saver sets power (bias 15), balanced balance_performance (6), performance performance (0), on all 24 within half a second. The service takes 1.2 s to start, beside other work of the start, and holds 2 MB.
- 2026-12-24T06:49Z done

## Result

The three modes reach all 24 threads of the lab PC's processor.
