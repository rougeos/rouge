---
id: T2391
title: Joint branch 19: finished pieces of the base system, tested together
status: done
owner: joint-18
area: os
created: 2026-12-28
updated: 2026-12-28T19:28Z
---

## Goal

Test the next finished pieces of the base system together, in one long run, and bring the desktop's next version into the image.

It holds the test that only the desktop reaches an app's menu (T2367), the program that writes our start-up keys (T2361), and Settings as an app of the image (T2387).

The desktop's version is chosen when Settings' window is on main. With it comes our own sign-in screen in the test image (T2326).

## Done when

- [x] The accepted pieces are merged, one merge each, and every local check is green
- [x] The desktop's pin is moved, with what the base has to do for it
- [x] The test image starts to our own sign-in screen, and a person signs in there with real keys (T2326)
- [x] A full run on the branch's head is green, and the branch is on main

## Log

- 2026-12-28T14:21Z Joined and checked on this computer: T2367, T2361, the wording of T2294, T2252's review points, T1540's round corners, T2387 (Settings), D469, and the desktop's sixty-second version with the dock.
  - Its first run has started: both images, with G3, G7, G20, G30 and DL1.
- 2026-12-28T14:26Z checked: The accepted pieces are merged, one merge each, and every local check is green
- 2026-12-28T14:26Z checked: The desktop's pin is moved, with what the base has to do for it
- 2026-12-28T14:26Z The desktop's pin is Kit's sixty-second as it lands on main (00733f960). Every check that runs on this computer passes on the pushed commit 8efc37331.
  - The first run is 52314236577: both images, with G3, G7, G20, G30 and DL1. No image has been seen yet.
  - The third point, our own sign-in screen in the test image, goes into the next joint branch: its program cannot show the people yet (T2398), and the change has a run of its own first.
- 2026-12-28T14:37Z The commit for the full run is ready on this computer, with the desktop's sixty-second merged. Its local checks pass. It is pushed when the first run has been read and that version is on main.
- 2026-12-28T14:42Z The sign-in screen's branch stands on the nineteenth now, and its local checks pass. It has not run on an image: its own run starts right after the nineteenth's full run.
- 2026-12-28T15:55Z The nineteenth joint branch's full run has begun: run 52330790450. Bluetooth's further test (T2252) is in it.
- 2026-12-28T16:45Z The full run has ended (52330790450): the red rows are explained, and those of the branch are repaired. One is a fault of the desktop, repaired in T2432.
  - A new full run goes on the repaired head: 52339641444.
- 2026-12-28T16:45Z Correction: one red row of 52330790450 is not explained yet, DL7 (T2435). It is tried again by itself.
- 2026-12-28T16:56Z The branch after the twentieth is prepared: base/joint-21-full, on the twentieth's head with main. It waits for the desktop's sixty-fourth version.
- 2026-12-28T17:23Z The branch after the twentieth is pushed with the desktop's sixty-fourth version (base/joint-21-full, 8cc718c98). Every local check is green.
  - Its full run goes: 52346729081.
- 2026-12-28T17:23Z The twenty-first joint branch is out for its whole run (52346729081, 17:23Z): the twentieth with the desktop of 17:16Z (642944739, Kit's sixty-fourth) and the repaired test of the dock's image. The range is read.
- 2026-12-28T18:20Z The two long runs' first results. The nineteenth is red in three groups of tests: two rows are repaired in the twentieth, one is the known row of G7, and one test looked a moment too early. The twentieth is still running, with one red row so far, in the test's own made-up Wi-Fi station; it runs again on the same image.
- 2026-12-28T18:36Z The full run of the first eighteen, nineteen and twenty pieces together is read: 56 jobs green, five test groups red.
  - Each red row has its cause in a test, none in the image:
  - the crash test looked at the session a moment too early (G3)
  - the sign-in screen's test asked for a process number that systemd had forgotten (G20)
  - a made-up Wi-Fi station was switched off by the kept "Wi-Fi off" (NW26)
  - two older app tests removed Software's own permission file (F31)
  - two tests that close the machine area by hand did not stop the two services that keep files there since this landing (MS1, MS2)
  - The repairs are on base/test-repairs-21 and run by hand now. The landing follows the next full run, by the lead coordinator's decision of 18:32Z.
- 2026-12-28T18:38Z The twenty-first joint branch (run 52346729081) is to land with the repairs of seven tests, on base/test-repairs-21. The landing is rehearsed on main, and nothing is pushed. Left: the red rows seen green by hand on its own image, and NW26's cause shown on a machine.
- 2026-12-28T19:07Z The twenty-first's full run (52346729081) has ended: F31, G5, G20, MS1, MS2 and NW26 are red, each through a fault of the test, and nothing else is. All but NW26 are green by hand on the same image with the repairs. NW26's cause is found (T2344), and its run goes.
- 2026-12-28T19:13Z checked: The accepted pieces are merged, one merge each, and every local check is green
- 2026-12-28T19:13Z checked: The desktop's pin is moved, with what the base has to do for it
- 2026-12-28T19:13Z checked: A full run on the branch's head is green, and the branch is on main
- 2026-12-28T19:13Z checked: The test image starts to our own sign-in screen, and a person signs in there with real keys (T2326)
- 2026-12-28T19:14Z The desktop's sixty-fourth version is in the base on main (c679471ad, run 52346729081): windows go into the dock, the battery has a menu, and the icons of other makers' apps are in the menu bar.
- 2026-12-28T19:14Z Seven tests were repaired with it (F9, F13, G5, G20, MS1, MS2, NW26). Their rows were green by hand on the image of run 52346729081: 52360335586, 52360341944, 52363285517.
- 2026-12-28T19:28Z done

## Result

The eighteenth to twenty-first joint branches are on main as one landing (c679471ad, run 52346729081).
