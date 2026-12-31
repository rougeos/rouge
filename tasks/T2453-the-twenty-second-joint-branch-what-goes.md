---
id: T2453
title: The twenty-second joint branch: what goes in, and its whole check
status: done
owner: joint-22
area: os
created: 2026-12-28
updated: 2026-12-29T04:22Z
---

## Goal

Test the next finished pieces of the base system together, in one long run, and bring the desktop's sixty-fifth version into the image.

It holds the question at an app's first start (T1733), our core apps in the image (T515), commands on the computer from a dev environment (T2355) and several people signed in at once (T1940).

With them come a start entry that is whole after a power cut (T2433), a network of its own for each person's apps (T2143), the packages for typing Korean and Chinese (T2308), and a desktop that hangs and is started again (T2442).

A piece whose own run is red comes out again. Others may join before the full run.

## Done when

- [x] The accepted pieces are merged, one merge each, and every local check is green
- [x] The desktop's pin is moved, with what the base has to do for it
- [x] Every piece that needs an image run of its own has a green one, or is out again
- [x] A full run on the branch's head is green, and the branch is on main

## Log

- 2026-12-28T19:51Z started
- 2026-12-28T19:51Z The ten pieces are merged locally, one commit each. Three things where two pieces meet need a repair of their own before the push.
- 2026-12-28T20:20Z The tree is whole: fifteen branches merged, the desktop's new version pinned in 19 elements, and four repairs of what no single branch could show. All local checks are green on it; not pushed yet, it is being read.
- 2026-12-28T20:22Z Pushed as base/joint-22-full at 9594c1e6f2, after it was read; the full run is 52378108775.
  - All 41 source checks pass in the build machine, and every separate check on the Mac.
  - It holds thirteen branches in fifteen merges (the line before this one said fifteen branches): T2442, T1733, T2433, T515, T2355, T1940, T2308, T2143, T2305, three checks without a pipe, the desktop's sixty-fifth version with T2441, T853, and T2341 with T2409.
- 2026-12-28T20:23Z checked: The accepted pieces are merged, one merge each, and every local check is green
- 2026-12-28T20:23Z checked: The desktop's pin is moved, with what the base has to do for it
- 2026-12-28T21:14Z The first full run is red in the check of our units against the running system's rules. Repairs of that and of four test rows go on a branch beside it, for a whole run of its own; the first run goes on, for its other tests.
- 2026-12-28T21:33Z The final tree is whole: the repair of the two units, those of the test rows, and one count of checks. All source checks are green, and every step of the image check passes on the first run's Arm images with the repaired units in them. Its run starts when the first run's x86_64 image is built.
- 2026-12-28T22:13Z Taken over by a new session of the same name. While the full run of the final tree goes on, the landing is prepared and the twenty-third joint branch is started locally.
- 2026-12-28T22:40Z The full run of the final tree has two red rows so far, each in a test's own list and with a cause of its own. Both are repaired in one commit, tests only; the image stays as it is.
  - G33: the image's own app installation (T515) is a new place where a sign-in looks for units; it lies in the image and holds none.
  - G25: the helper of the apps' network (T2143) is a service of the system under the person's number, and has the computer's language.
  - The two rows run again on the same image once the other jobs have ended.
  - The twenty-third is joined locally: seventeen branches so far, not pushed.
- 2026-12-28T22:41Z The line before this one counted wrong: the twenty-third holds fourteen branches so far.
- 2026-12-28T23:15Z The second full run is on e702e8c8f0 (52404729987), with the repairs of four tests: G25, G33, G35 and K3.
  - The twenty-third joint branch is together locally, with the desktop's sixty-sixth version merged. Source checks 38 passed, 0 failed, 4 need Linux. No image yet.
  - Its pin of the desktop moves after the twenty-second is on main: until then main lacks one commit that the image has already (T2441).
- 2026-12-28T23:17Z The twenty-third joint branch is read and its first full run started (52406749707, accounts-root 52406749755), at 97089334df.
  - It has today's desktop version. The next one goes in once the twenty-second is on main, and then a second full run follows.
  - The look at a sleeping Windows (T2467) is in it for this run only: its review points are repaired first, or it comes out before the landing.
- 2026-12-28T23:50Z The second round of the twenty-third joint branch is prepared locally: six more changes on top of the head under test, and the step that moves the desktop's pin is written and tried.
  - clippy on the ten changed crates named three places in new lines, all of them style, and they are repaired. The tests of the person network (23), the network service (117) and the picture helper (40) pass.
- 2026-12-29T00:02Z checked: Every piece that needs an image run of its own has a green one, or is out again
- 2026-12-29T00:02Z checked: A full run on the branch's head is green, and the branch is on main
- 2026-12-29T00:02Z done
- 2026-12-29T00:34Z The second round of the twenty-third joint branch stands locally, but for one test that waits for its run by hand.
  - In it now: the desktop's sixty-seventh version, the names of sound outputs, and the microphone's repaired rows. The source checks pass, 42 of 42; no image has been built from it yet.
  - The test of a shrink that is cut off was not judged because the test image has grown by 372 MB on the same disk. Its machine gets a disk of 14 GiB.
- 2026-12-29T00:57Z The twenty-third joint branch goes on without the microphone's rule (T2299), which comes with a later branch.
  - Its three merges are reverted on a branch of its own. The source checks pass, 42 of 42, and so do the tests of the services it touched. No image has been built from it yet.
- 2026-12-29T01:19Z The shrinking folder's test is green on the twenty-third's image, and this time it was judged: the account service was ended in the middle of a shrink, and nothing was lost.
  - The test with two real desktops (G45) runs on the same image now. The full run's tests have begun.
- 2026-12-29T01:43Z The first full run (52406749707) is read: 67 jobs green, and red only the three tests whose repair was already green on an image by itself: the cable with a router that is away (NC12), and the two of the dev mode's switch (AC19, AC20).
  - The second round is pushed and in its full run (52427324947), without the microphone. It holds those repairs, the desktop's sixty-seventh version, the names of the sound outputs, and the word on the screen when a start is slow.
- 2026-12-29T03:17Z The twenty-third's second full run stopped at both images, at a check of ours: it looks for the names of the tests' options in the desktop's program for people, and the desktop now hands another program an option of the same name.
  - The check is repaired and was tried on real builds. The third run is 52439662278, on what was built already, with main merged.
- 2026-12-29T04:22Z The twenty-third's third full run (52439662278) is over: both images, both lints and every ARM job are green, and three test groups on x86_64 are red. All three are faults of the tests.
  - PA: the serial console lost part of one line, and the test knew a start by that line alone. Now any of three lines is enough.
  - NC12: the test counted how often a new address was asked for, but for every card of the machine and not only for the cable it judges.
  - NW16: the test's own radio was not heard once, while the network was joined again. It is looked for once more now; joining is judged in other parts.
  - Three red groups mean a second full run by our own rule: e41fcde35e (with main merged), run 52448023589.

## Result

On main as 463cddb27f at 00:00Z on 29 December, after a full run with every job green (52404729987). One row was not judged for want of room in the test's folder (S-C-died); it is repaired with the twenty-third.
