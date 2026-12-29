---
id: T2600
title: Checks: some motion checks are never judged on hosted machines
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-29
updated: 2026-12-29T20:15Z
---

## Goal

Some checks end as "not judged" in nearly every run, since the hosted machines are too slow for the way they measure. The run is green, and nobody has checked anything.

Counted on 2026-12-29 over the last five whole framework runs, eight readings of each check:

- `onblack.content-comes-with-its-blur`, `onblack.content-goes-with-its-blur` and `onblack.content-starts-40-ms-behind`: never judged.
- `onblack.empty-goes-with-its-blur`: judged once. `onblack.notices-come-with-the-column`: judged twice.
- `canvas.switch`: judged once, and that reading was red.

Wanted is a way of measuring that a slow machine cannot spoil, such as a clock that the check moves itself, frame by frame. A longer wait or a wider limit is not it.

## Done when

- [x] Each of the named checks is judged in at least nine of ten hosted runs, on both processors, or is taken out with the reason written down
- [x] A real fault put back in each (the blur late, the fade cut short, a slow switch) turns it red on a hosted machine
- [ ] The kit run's summary names a check that was not judged in the last five runs, so that this is seen the next time without counting by hand

## Log

- 2026-12-29T12:44Z Seen on main too: run 52520131188 (042d55e640), x86_64, canvas.switch red for one entry of 130 (HowAComponentIsWritten, 6.48 frames, round 1). The job is run again by Apps; a second time for the same entry would be a finding.
- 2026-12-29T12:50Z The same run on main (52520131188), arm64: canvas.switch UNJUDGED again. The runner was 1.54 times slower than the measure expects; median 2.1 frames, worst 5.93, none late or missing. So the limit of 6 frames and the noise of a shared runner lie close together, on both processors.
- 2026-12-29T14:36Z One more of this kind: 'frame time, two hundred stuck windows' in the desktop's run, drawn without a graphics card (gles, arm64). p95 was 13.7 and 16.1 ms in two runs and 17.3 ms in a third on the same compositor code; the bound is 16.7 ms. The step ran alone with 3.6 processors free.
  - It needs what the canvas checks have: the runner's own speed is measured, and a slow runner gives no verdict instead of a red one.
- 2026-12-29T15:06Z Another run of main without a verdict (52542182632): the runners were 1.49 times (arm64) and 1.99 times (x86_64) slower than the measure, so canvas.switch judged nothing on either.
  - Figures: arm64 median 2.1, worst 5.9, none late; x86_64 median 2.4, worst 7.2, 11 late.
  - A verdict came in one of the last two runs of main, on one processor of two. That is the thing to repair: a measure that holds on a slow runner, such as counting the work done and not the time, or a second try on another runner.
- 2026-12-29T15:47Z started
- 2026-12-29T15:53Z Pushed kit/t2600-judged: onblack motions recorded on a slowed animation clock (test-hooks request motion_scale), canvas.switch frames scaled by a speed sample taken before each press, a judged job naming checks unjudged five main runs running.
  - Hosted trials started on both processors: onblack before (gh-52557268209, gh-52557287040) and after (gh-52557212625, gh-52557233613), canvas.switch with a busy-wait fault (this step).
- 2026-12-29T16:26Z Hosted, onblack before (joint-74): the five unjudged checks judged 0 of 5 rounds on each processor (empty-goes 5 of 5 on x86_64); on_black 30 s.
  - With the slowed clock: 10 of 10 on both, but 51 s, so only the three recordings that need it are slowed now, for the motion's own time.
  - canvas.switch: a speed sample before every press was tried and dropped (it measured what the previous entry was still running; 40 ms of added work passed). Frames are now divided by the gauge's ratio taken before the switches.
  - Trials of the final form are running.
- 2026-12-29T16:54Z Hosted, the five onblack checks in their final form: judged 10 of 10 rounds on arm64 and on x86_64 (gh-52565461570, gh-52565514737), before 0 of 5.
  - Faults put back turn each red on both (gh-52565488633, gh-52565536809): blur trailing the fade, fade cut to half, delay 0 and 120 ms, notices with an entrance of their own.
  - on_black takes 32 s, before 30.6 s.
- 2026-12-29T16:57Z The seventy-fourth's desktop run (52560918335), x86_64: 'frame time, two hundred stuck windows' red once more, drawn by the processor alone: p95 5.41 ms, bound 5.0, mean 3.79; other programs had 540 ms of processor in those 386 ms.
- 2026-12-29T17:11Z Ready for review on kit/t2600-judged (4f37254a49); merges with kit/joint-74 (0467fc4) and later head without conflicts.
  - canvas.switch: 10 of 10 judged and passing on each processor; 40 ms and 25 ms added to every render fail it (gh-52566631155 arm64, gh-52566659130 x86_64).
  - Two hundred stuck windows: judged beside the same windows answering; passes with the compositor held to 1 or 2 processors, 80 us more per stuck window fails it (gh-52564664221, gh-52564694769).
  - The judged job was tried on three main runs' own logs, not yet in a workflow run.
  - It already shows other checks never judged: drag-out.gtk and launches.private-tmp.real, launches.serving.*.
- 2026-12-29T17:11Z checked: Each of the named checks is judged in at least nine of ten hosted runs, on both processors, or is taken out with the reason written down
- 2026-12-29T17:11Z checked: A real fault put back in each (the blur late, the fade cut short, a slow switch) turns it red on a hosted machine
- 2026-12-29T17:12Z Read by the coordinator and in the seventy-fourth's joint branch (4f37254a49). The two speed checks compare with the same machine a moment before, and small added work still turned them red: that is a measure, not a wider limit.
  - Item 3 shows itself after five runs of main.
- 2026-12-29T17:35Z The seventy-fourth's second run went over the stuck windows' bound on x86_64 by 0.04 ms: stuck frames cost up to 2.5 times the answering ones there with nothing wrong, so a factor of 2 was no bound. It is 3 now; a fault of 25 microseconds a window is run against it.
  - A second check there failed for a slow machine: the two blurs that wait. Its picture was right, but a second frame was drawn before it was taken. The scene is now set again then, twice at most, and a wrong picture fails at once.
- 2026-12-29T18:31Z Build 74's whole run of the desktop on both processors: one red among all its checks, on arm64, `material_shared`: the failure of the shared steps.
  - The counts show an ordinary frame that was still on its way as the count began (15 blurs in 14 pieces, in place of 12 in 13). The picture was right and the failure was told once.
  - The check counts from rest now, with the same exact numbers (f10029fc66). It is tried with such a frame forced, on both processors.
  - The picture that comes late (5028f1785b) was forced too: late once passes 3 of 3 on both, always late is red.
- 2026-12-29T18:39Z The count from rest is proved on both processors (gh-52586426989, gh-52586454577): 6 of 6 green as it is, 3 of 3 with a late frame forced, where the check as before is red. Without the failure it is red.
- 2026-12-29T18:47Z On main (6e252fc20d). The runs' summary names what was not judged in the last five runs on main; it is read again once there have been five.
- 2026-12-29T19:46Z Main's run of the 75th (52596608761) had one red in about 34,000 checks: two hundred stuck windows, x86_64, p95 5.76 ms where 5.6 are allowed, while other programs ran on the runner. The usual figure is 1.3 to 1.5 ms. The bound stays. The check now measures up to three rounds and judges the best, as another program's turn lengthens one round and a real cost lengthens each. Proof, quiet, under bursts of load and with a cost put in, is running.
- 2026-12-29T19:57Z Main's framework run of the 75th (52596608547) is green on every job, with a verdict from each canvas check.
- 2026-12-29T19:58Z Correction: that run is not green on every job. behaviour-8 on x86_64 has one red, the bar's music (music.py, the last player to start is not shown). It is being looked at.
- 2026-12-29T19:58Z The red of main's run (music.py, x86_64) was the check's: its three players started within milliseconds, and one that plays before the desktop follows it is counted when it answers, so the bar may show another than the last. The step is about pausing them, whichever is shown. It now waits until each is seen. In the 76th build.
- 2026-12-29T20:05Z The lock prototype's sign-in that did not go (lock-move.gold.signs-in-again, once, on main's run of the 74th) did not come again in 14 rounds on x86_64 (gh-52594529006); two more under load failed by time alone, elsewhere. Nothing shows that the library loses a key. If it comes again, the step presses Return a second time and says what happened.
- 2026-12-29T20:15Z Proof of the best of three rounds (gh-52599872182 arm64, gh-52599881361 x86_64): 11 normal rounds on each pass, five of them beside programs that come and go, and with 25 microseconds more for each window it is red three times of three, 8.3 to 8.8 ms where 5.1 are allowed. Three other checks of that step are red in such a job always, as it has no program that draws the spinner's sheet; the whole run has it.
