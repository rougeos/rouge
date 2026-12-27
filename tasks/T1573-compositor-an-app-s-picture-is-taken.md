---
id: T1573
title: Compositor: an app's picture is taken into a frame once it is finished
status: done
owner: kit-coordinator
area: kit
created: 2026-12-26
updated: 2026-12-26T07:13Z
parent: T1566
---

## Goal

A steady 120 pictures a second means that no app can make the desktop late (T1566).

An app hands over a picture when it has told the graphics card what to draw, not when the card is done. The desktop then draws with that picture, or shows it as it is (T1567), and its own frame can end only after the app's work.

So a window's new picture should be taken up when it is finished, and the last one kept until then. The library we stand on has what is needed for this. No new protocol is offered to apps in this task.

It comes before an app's own picture is shown directly by default (T1567).

## Done when

- [x] It is shown on a hosted runner what happens today to the pointer and to another app's animation while one app's picture is not finished: measured, not only read in the code
- [x] A window's new picture is taken into a frame only once it is finished; until then its last one stays, and nothing else on the screen is late
- [x] What belongs together stays together: a window and its synchronized parts, a size given and the picture that answers it, a popup, a drag's picture, the pointer's
- [x] A picture that is finished when it comes costs no frame more than today, read by turns over ten rounds
- [x] Checks, each seen red with its fault, and the whole desktop run green

## Log

- 2026-12-26T00:44Z started
- 2026-12-26T00:44Z Branch kit/t1573-ready-pictures from origin/kit/joint-v (24cf1d9b8). Reading the code and the library's pin; then a plan to the coordinator.
- 2026-12-26T00:46Z Plan sent to the coordinator (message 10511). First look at a runner's fences started: hosted job gh-51872900818 on the throwaway branch kit/t1573-trial.
- 2026-12-26T00:58Z -
- 2026-12-26T01:01Z Step 1 shown on a hosted arm64 runner: a slow window finished 100 ms after its commit, beside an animating one (vgem holds the fence; headless; trial branch, never landed; job gh-51873792527).
  - pixman: a frame every 100 ms instead of every 16.7, the other app's animation with it; a pointer movement answered after 92 ms (median) instead of 0.2.
  - OpenGL ES on llvmpipe: frames stay at 16.7 ms, but the picture is taken before it is finished (22 of 22 composed pictures).
  - Not shown: a real card, where the wait is in the card's own work.
- 2026-12-26T01:01Z checked: It is shown on a hosted runner what happens today to the pointer and to another app's animation while one app's picture is not finished: measured, not only read in the code
- 2026-12-26T01:03Z The change and its check step are on kit/t1573-ready-pictures (540f62b75). Hosted job gh-51874828861 builds it, runs the step, and puts six faults back one at a time.
- 2026-12-26T01:56Z Branch put on kit/joint-v2 (merge 6027563f2), head fefe5068c. front_fullscreen read: it names a window by its mode and its place in the stack, so a held commit leaves the last finished picture on the plane. Hosted job gh-51880551242: clean step, seven faults, ten rounds by turns.
- 2026-12-26T02:20Z Read by the coordinator, whole, and accepted with two small changes (fewer descriptors for a held picture, one log line a client).
  - Job 51880551242: the clean run is green on both painters, and seven of seven planted faults are red.
  - Ten rounds by turns on a hosted runner: with nothing held, no difference outside the noise. A commit held in every frame costs about 0.08 ms of the processor on OpenGL ES, and nothing on pixman.
  - Next: the whole desktop run on the branch, with the workflow's own step that loads the kernel's test fences.
- 2026-12-26T02:21Z kit-coordinator accepted the change (seven faults red, frame times). Two small changes made: a held picture is waited for on its own descriptors (fewer descriptors), and the line at 64 is once a client. Next: a short job, then the whole desktop run.
- 2026-12-26T02:55Z Result: accepted by kit-coordinator, and taken as one commit into the next build's tree (kit/joint-y).
  - Hosted job gh-51885937054, at the branch's last change: clippy clean, 368 unit tests passed, the step green on both painters, the two faults run again red.
  - Shown earlier (gh-51883140236): seven of seven faults red; ten rounds by turns, finished pictures cost the same before and after.
  - My own whole desktop run (51886789731) was stopped on the coordinator's word: the joint tree's run judges the change.
  - Not ticked: the drag's and the pointer's pictures have no check of their own (they keep the last finished picture by the same hold); the whole desktop run is the joint tree's.
- 2026-12-26T02:55Z checked: A window's new picture is taken into a frame only once it is finished; until then its last one stays, and nothing else on the screen is late
- 2026-12-26T02:55Z checked: A picture that is finished when it comes costs no frame more than today, read by turns over ten rounds
- 2026-12-26T02:55Z assigned: kit-coordinator
- 2026-12-26T04:14Z checked: Checks, each seen red with its fault, and the whole desktop run green
- 2026-12-26T04:14Z On main in 9b60180aa: an app's picture is taken into a frame once it is finished; kit run 51890867453 and desktop run 51890870472, read job by job.
  - The workflow's step that opens the kernel's test fences lost a race in its first real run: udev set the device's own rights after ours. The step waits for udev now, and fails by itself when the device is not open to the check.
  - Left: the pictures of a drag and of the pointer are held the same way and have no check of their own (item 3).
- 2026-12-26T04:15Z The check that is missing (a drag's picture and the pointer's, item 3) goes to a new agent, t1573-last-checks, together with T1578's kernel that refuses.
- 2026-12-26T04:15Z assigned: t1573-last-checks
- 2026-12-26T04:15Z Item 3's missing check (the drag's picture and the pointer's): branch kit/t1573-last-checks from origin/main a80fe274f; reading the code.
- 2026-12-26T04:19Z Item 3's checks written (ceb46fe6f on kit/t1573-last-checks); hosted trial gh-51895823450 builds, runs the step three times and puts two faults back.
- 2026-12-26T04:38Z Item 3's checks are seen red with their faults, branch kit/t1573-last-checks (not landed). The code was right: no change to it.
  - gh-51895823450: clippy clean, three clean runs (PASS: 0 failed, 173 PASS lines); pointer picture not held: 9 failed on pixman, 7 on OpenGL ES; drag icon not held: 11 and 9.
  - gh-51896867087: four clean runs; gone client not let go: 4 failed each; drag's end keeping the picture: 2 failed each.
  - The step takes about 10 s on each painter (6 s on main, same job).
- 2026-12-26T04:39Z checked: What belongs together stays together: a window and its synchronized parts, a size given and the picture that answers it, a popup, a drag's picture, the pointer's
- 2026-12-26T04:39Z Item 3's check is read and accepted (kit/t1573-last-checks 2ea1929e6): the pointer's picture and a drag's icon wait for the card like a window's, and come with the hot spot or the offset of their commit.
  - Clean four times on both painters, 173 checks each (gh-51895823450, gh-51896867087); five faults red on the lines named for them.
  - The code was right: nothing in it changed. The check goes into the build after the twenty-third.
- 2026-12-26T04:39Z assigned: kit-coordinator
- 2026-12-26T07:13Z done

## Result

On main since the twenty-second build (9b60180aa), and its last check in eeeb41b7b: an app's picture is taken into a frame once it is finished, and until then its last one stays; kit run 51909631493 and desktop run 51909634369, read job by job.
- Before, a frame could end only after the slowest app's work. Now a slow app is late alone: the pointer, the other apps and the desktop keep their pace.
- The last check holds an app's own pointer and the picture of a drag to the same rule. It found no fault.
- What it does in a session on a real machine is read with T1566.
