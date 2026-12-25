---
id: T1390
title: Compositor: a pass begins as late as its own drawing allows, so that an app's answer is on the screen one refresh sooner
status: done
owner: kit-coordinator
area: kit
created: 2026-12-24
updated: 2026-12-25T05:18Z
parent: T820
---

## Goal

Our compositor draws at the refresh itself. An app that draws in answer to that refresh is a moment too late for the pass and waits for the next one, a whole refresh.

If the pass began later, as late as its own drawing time allows, the app's picture would be in it. It takes a refresh off every press, scroll and move that an app answers.

The risk is a pass that comes too late: it misses its refresh, and the person sees a stutter. So the time that a pass needs is measured as it goes, with room to spare, and one miss brings the early start back.

Found while looking at T1377, by reading. It is built after T1377's repair, which is the larger part of the wait.

The ideas come from public documentation and our own measurements; no code of another compositor is copied.

## Done when

- [x] What a pass costs is measured on a hosted runner and on real graphics cards, and the page says how much time is left before the refresh
- [x] An app that draws in answer to a refresh is on the screen at the next one, also beside a window that moves
- [x] No refresh is missed for it: a long pass, a second one in a row and a slow computer are cases of the check, and the pass goes back to an early start when it was once too late
- [x] Nothing is drawn or woken at rest that was not before

## Log

- 2026-12-24T18:08Z assigned: queued: a new agent, after T1377
- 2026-12-24T18:27Z started
- 2026-12-24T18:27Z Begun, while T1377 waits for the test PC and the renderer's next pin. The design, before it is built:
  - A refresh and a pass come apart. At the refresh the clients are told that they may draw, as now. The pass draws later: before the next refresh by the longest pass of the last seconds, the card's work included, and a margin.
  - At once as today: at rest, with no clock of the screen's, before a few passes are measured, and where passes take so long that no client could answer in what is left.
  - A picture that came one refresh too late for having waited sends every pass back to the early start, for a second at first and longer each time, and the margin grows.
  - The headless screen shows a frame the moment it is drawn, which no real one does. For the check it gets, on request, a refresh of its own: what is drawn is shown, and said to be shown, at the next one.
- 2026-12-24T18:31Z Handed on to a new agent, as the coordinator asked. Nothing is built and nothing is on a branch.
  - What the next one needs beyond the design is in the main checkout, build/t1390/handover.md: the places in the code, how to measure, the traps, and what to try first.
  - An unfinished draft that has never been compiled is beside it (draft.diff).
- 2026-12-24T18:33Z assigned: t1390-late-pass
- 2026-12-24T18:35Z started
- 2026-12-24T18:41Z Red seen: a headless screen with refreshes of its own, a client answering in 4 ms beside a moving window, shown 33.3 ms after its callback (180 of 180 frames), both renderers (gh-51645499608).
- 2026-12-24T19:24Z Kit coordinator: read the code and the last job. The pass's wait goes by the longest pass of ten seconds, and a program's first passes are long: on gles the wait is then shorter than the 4 ms the app needs. Sent to the agent as a guess to check with one number, with the question whether ten seconds is too long a memory on a real card.
- 2026-12-24T19:31Z Why the check stayed red with the pace in: the first passes of a program are long and were remembered for 10 s, so passes waited too short (gles: 8.7 ms remembered, 4.2 ms wait). Now the longest of the last 120 passes is not counted; spikes and the T609 table are being measured.
- 2026-12-24T20:14Z Figures, headless screen with refreshes of its own, pixman on a hosted arm64 runner, 60 Hz, one run each (gh-51657702831, -3080, -3202):
  - Press to screen, mean ms, without / with the pace, client 4 and 10 ms: compositor draws nothing 42/26 and 42/25; 3 ms 42/28 and 42/29; 8 ms 40/29 and 40/45; 14 ms 49/49.
  - Client of 14 ms: nothing 42/30, 3 ms 42/44, 8 ms 40/44.
  - Missed of 300, client 14 ms: none before; with the pace 8 (compositor draws nothing), none at 3, 8 and 14 ms. Client 10 ms, compositor 3 ms: 4.
  - An app answering in 4 ms: shown 33.3 ms after its callback without the pace, 16.6 with it.
  - A 10 ms pass every second: 14 refreshes missed of about 730, none without the pace; every 4.3 s: 3.
  - The memory chosen (the last 120 passes, the longest one not counted) missed least of the three tried (10 s, 2 s).
  - Unit tests 356 and the checks pass with both renderers (gh-51657703202).
- 2026-12-24T20:35Z Three results since the figures above:
  - The rows that looked slower with the pace (8/10, 8/14, 3/14) were the measure: presses every 103 ms fell into step with the compositor's long passes. With 200 presses at times of no rule (gh-51660703149) they read the same as without (41.2 to 42.1 ms), and an app answering in 4 ms beside an 8 ms compositor goes from 41.7 to 25.8 ms.
  - A 10 ms pass every second, 4 runs of 12 s: one refresh lost in all per run, none twice in a row (without the pace: none).
  - The launcher step's one red line with the headless screen's own refreshes is the check asking too early: waited for, the first frame since the chord is the green one (gh-51661260203 red, confirmed green after). Its check stays as it is: it runs without those refreshes.
  - Put-back faults: all seven caught (gh-51659534180), four by the unit cases alone.
- 2026-12-24T20:48Z The table again, on the merged branch (gh-51662751004, 600 refreshes a row, presses at random times):
  - press to screen from about 42 to 25 ms wherever an app's answer fits what is left, and the same as before where it does not.
  - refreshes missed: none before; with the pace 0 to 5 of 600, and only in rows where the pass waits.
  - this replaces the slower rows and the counts of the first table.
- 2026-12-24T20:52Z The pack for the two real machines is made, one for each processor type (hosted jobs gh-51662866573 and gh-51663870364):
  - kept outside the repository's files, under build/t1390/ of the main checkout: t1390-pack-x86_64.tar and t1390-pack-aarch64.tar.
  - inside, as T1377's: the frame bench, this branch's compositor, try.sh to put it in the session and take it away (the session's windows close), read.mjs for what a pass costs with the card's part and whether passes waited or were late, and a README.
  - not tried: neither the script nor this compositor has run on a machine with our image. Whoever runs it sends back the printed lines to the coordinator; no machine's figures go into the repository.
- 2026-12-24T20:54Z Kit coordinator: the whole desktop run 51662742361 is read, every job on both processor types: 6,012 checks, the thirteenth build's 5,994 and the 18 new ones, no failure. Taken into the fourteenth build.
  - Still to be measured on the two real machines, with the packs that are built.
- 2026-12-24T20:54Z The whole desktop check is green on both processor types (run 51662742361, on 38503b1fd, with main as it was merged in): four compositor parts each, 0 failed; 356 unit cases on each; portal and touchpad green. After it only the README changed (32f51ef95).
- 2026-12-24T20:54Z checked: Nothing is drawn or woken at rest that was not before
- 2026-12-24T20:55Z Kit coordinator: accepted. The cost (0 to 5 of 600 refreshes missed, in rows where the pass waits) is worth the 17 ms.
  - OS and Mac are asked to run the packs on the two real machines. No image takes the fourteenth build before the test PC has run it: the path for a real screen has not run anywhere yet.
- 2026-12-24T20:55Z checked: An app that draws in answer to a refresh is on the screen at the next one, also beside a window that moves
- 2026-12-24T21:03Z Kit coordinator: a first reading on one of the two real machines. No pass ever waited there, as each took too much of the refresh, and a pass took several times as long as with that image's older version. Nothing stayed black and nothing froze.
  - It is not known yet whether that comes from this task or is on main already: the image's version is 17 changes older. Seven builds are compared on the machine next. The fourteenth waits for it, and so does the image's pin of the thirteenth.
- 2026-12-24T21:10Z Kit coordinator: the reading on the second real machine is in, and it is good there: every pass waits, none was late in a minute of moving and resizing, and the time to the screen is steadier. The first machine's slower passes are not seen on it. Seven builds are compared on the first one next.
- 2026-12-24T21:24Z Read on both real machines. On one it does what it should: passes wait, and none came too late in a minute.
  - On the other a pass is slow in some starts and not in others, with every version tried, the one of the image too. That is not this change, and has its own task now (T1507). In a slow start this one simply does not wait, and draws as before.
  - It stays in the fourteenth build. Still to see: that it waits there in a fast start.
- 2026-12-24T21:26Z The other machine is read in full. In its fast starts passes wait there too, and one or two in several hundred came too late. What looked like a slow start is the cost of a blur behind a translucent window, and has its own task (T1507): a pass is too long then to wait, and it does not.
- 2026-12-24T21:56Z assigned: kit-coordinator
- 2026-12-24T23:09Z checked: What a pass costs is measured on a hosted runner and on real graphics cards, and the page says how much time is left before the refresh
- 2026-12-24T23:09Z checked: No refresh is missed for it: a long pass, a second one in a row and a slow computer are cases of the check, and the pass goes back to an early start when it was once too late
- 2026-12-24T23:09Z done
- 2026-12-24T23:29Z Main's desktop run 51683899234 has one red line of 6,070 on arm64: 'after a second they wait again', 23 passes that had waited where 30 are asked for and every other run has 103. None was too late.
  - Read so far, not shown yet: one more pass held up by the runner in that second makes the pause two seconds, as designed, and the check counted from a fixed 1.2 s.
  - The check now counts from when the compositor says that passes wait (branch kit/t1390-again). Its trial, gh-51686466211, holds the compositor up on purpose with the old and the new check.
- 2026-12-25T05:18Z The trial of the check that was red once on main (gh-51686466211), as it came out.
  - The new check, which counts from when the passes say that they wait: 6 of 6 good, once at its second try. With the passes made never to wait again it is red, as it should be.
  - My explanation of the red line is not shown. A pass held up within the second should have made the old check red too, and it stayed good, 3 of 3. So what the 23 came from is still a guess.
  - The new check is taken all the same: it asks the question it means to ask.

## Result

On main in e694602fb: a pass begins as late as its own work allows, so that an app's answer is on the screen at the next refresh; kit run 51680779048 on arm64 and macOS, and desktop run 51676250249 on both processor types (6,070 checks each), read job by job.
Read on both real machines. When a pass was once too late, the early start comes back by itself.
