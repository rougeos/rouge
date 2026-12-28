---
id: T1308
title: Memory guard: apps are paused when memory runs out, and the person chooses
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-24
updated: 2026-12-27T03:25Z
blocked: The first part is on main and only watches. What is left waits for T1622 (three points before pausing may be switched on) and for the desktop's dialog (T1485).
parent: T114
---

## Goal

When memory runs out, apps are paused and the person chooses what to quit. Nothing is ended without an answer (D173, D197).

The guard is decided and described in spec 32 section 2.2, and was never a task. Until it exists systemd-oomd ends an app, which is what the owner chose against.

It pauses early enough that the compressed memory still has room: for the dialog, and for one password check (512 MB), so that a locked screen can be opened while apps are paused.

It gives the desktop the list of what is paused, and two orders: end this one, go on.

## Done when

- [ ] A program that takes all memory is paused, not ended, and the desktop goes on drawing
- [ ] While apps are paused a locked person is let in
- [ ] Agents and dev environments are paused and listed by name with the apps
- [ ] The limits come from a measurement on machines of 8, 16 and 32 GB, and are in spec 32
- [ ] The old settings that end an app stay only behind the guard, as the last step before the kernel's own

## Log

- 2026-12-24T08:24Z assigned: t1308-guard
- 2026-12-24T08:24Z started
- 2026-12-24T08:25Z Reading done. Waiting for a VM turn: T1313 and T1317 are making theirs. Writing the trial scripts meanwhile.
- 2026-12-24T08:29Z Trial scripts written (guard prototype, fast filler, compositor latency meter). Image: T1313's kept aarch64 one (main 4f9997b2), APFS clone. Still waiting for the VM turn.
- 2026-12-24T08:50Z VM disk made (main 4f9997b2, kernel 7.4.0). Waiting for another agent's VM to end before starting mine.
- 2026-12-24T08:59Z Still waiting for the VM turn (T1317's VM up, T1313/T1238 and T1321 runs around it).
- 2026-12-24T09:11Z My VM is up (4 GiB, 4 processors). Trials start.
- 2026-12-24T09:25Z 4 GiB, observe: a heavy load of 1.4x memory beside the desktop already makes oomd end a healthy app today. Candidate rule: room (free + what zram can still take) under 1 GiB, or full stall over 25% for 20 s. Now running with the freeze.
- 2026-12-24T09:34Z Freeze works (5-90 ms, password check 4.6-5.0 s passes, latency under 80 ms). Found: after the pause, oomd's 90% swap rule still ends a paused app during the password check. Testing with the rule moved later.
- 2026-12-24T09:39Z Serious: after app.slice stayed frozen with a service launch into it, the user manager stopped answering and the session ended. Checking this on purpose next.
- 2026-12-24T09:52Z Confirmed: with app.slice frozen, one service start there leaves the person's manager stuck in clone (state D) until thawed. The guard cannot freeze the slice as a whole.
- 2026-12-24T09:59Z Freeze per unit through the manager is safe (stop/restart/reload on it are refused, no hang); by file write they hang the manager. Restarting the VM at 8 GiB for the second round.
- 2026-12-24T10:10Z 8 GiB: the stall rule alone pauses a healthy load and pauses early; tightened to 'stall only when room is under 2 GiB'. After a pause little memory is free, one password check took 36 s; now trying the guard pushing paused apps' memory out itself (memory.reclaim).
- 2026-12-24T10:22Z 8 GiB round done. A frozen window is disconnected by the compositor after a few hundred pointer moves (app lost on thaw). Waiting for T1321's VM to end for a last 4 GiB round of the full design.
- 2026-12-24T18:09Z Back after the usage limit. Finishing: the lock screen measurement in a 4 GiB VM and the page.
- 2026-12-24T18:21Z Design page done: build/t1308/design.md. Lock screen: the check answered at 44-180 MiB MemAvailable (idle apps 3.8 s), so T1305's look should be at room, not MemAvailable; reclaim pieces do not pay. VM stopped.
- 2026-12-24T18:22Z The design page is done and accepted. What was measured in a 4 GiB machine:
  - With everything at once paused, one by one and never as a group, a password is checked in 0.9 to 1.2 s and nothing is ended.
  - Today, with no guard, a healthy load of 1.4 times the memory already gets an app ended.
  - The rule looks at room: what is free plus what the compressed memory can still take. The lock screen's check looks at the same (T1305): it answers in under 4 s beside idle apps, where the old look would have refused the right person.
  - Decided from rules that stand (D197, D225): a person cannot end another person's app, and a locked screen offers no such thing to someone who has not signed in.
  - For the owner later, with the dialog to look at: a 4 GiB computer would pause and ask at about 1.2 to 1.4 times its memory.
  - Next: the service is built with pausing switched off, so that it only writes down when it would pause. It is switched on when the desktop has the dialog.
- 2026-12-24T18:25Z Build started (t1308-build): rouge-memory on base/memory-guard. Part A first: the rule, watch only.
- 2026-12-24T18:34Z Part A done: the rule, watch only; 17 unit tests pass and it runs by hand (no PSI in that machine).
  - At rest: 1 thread, under 2 MiB resident, about 5 ms of processor time in 60 s.
  - Recorded traces: the four bad loads are caught, the three healthy ones left alone. Part B begun.
- 2026-12-24T18:37Z Part B written: service, unit, element, pausing files, README; 31 unit tests pass. Next: MG1.
- 2026-12-24T18:46Z Pushed base/memory-guard (service, MG1) for a full run. Stall reading seen on a hosted runner with PSI; the trigger is refused in its container, MG1 checks it on our kernel. The account service's Release call waits for T1305 and T1317 on main.
- 2026-12-24T19:39Z Waiting for base run 51646749465 (every image builds the new kernel today: tests about 2 h 15 after its start).
- 2026-12-24T19:47Z The coordinator's own reading of the whole service, its units and its test is done: accepted, with one small thing for the next push.
  - If the list of paused units cannot be written, the line that says so would be written ten times a second for as long as memory is short. Once a shortage is enough.
  - The first outside reading runs. The second waits for T1487.
- 2026-12-24T19:57Z The first outside reading is in and judged; what holds goes to the builder in one round, all of it small:
  - After the person has answered, the guard could pause again on figures from before the answer.
  - Room counted memory that can never move to compressed swap, so a computer whose memory is held by devices would be paused too late.
  - One person's service manager that does not answer held up the word to everybody else's.
  - What could not be thawed at once was forgotten; it is kept and tried again.
  - Several steps of the test could be green or red by accident.
  - Two findings do not hold: the kernel refuses a control group's name with a line break in it, and refuses to rename one (tried on the test PC).
- 2026-12-24T20:04Z Repairs 1-14 committed, not pushed: cargo test 42 pass; tests for 1, 4, 6, 8 each seen failing without the repair. Push waits for run 51646749465 and main's image jobs.
- 2026-12-24T20:05Z The round of repairs is written (fa83ad16e, not pushed yet), read in full by the OS coordinator and accepted. 42 unit tests are green; those of the main repairs were each seen red without their repair.
  - The test on the image has not run with them yet. The push waits for the first run's result, and for main to have saved the new kernel.
  - After that: the second outside reading (T1487), then Kit's dialog (T1485).
- 2026-12-24T21:05Z Run 51646749465: MG1 is red. The guard as shipped passes its half; the files that switch pausing on are missing in the image, so the second half did not run. With its agent, together with the repairs from the first reading.
- 2026-12-24T21:06Z Pausing files were not in the image (the element used find): fixed, fails the build when one is missing, MG1 checks the folders. Pushed 0e9323a8b with the repairs, main merged; waiting for run 51666874218.
- 2026-12-24T21:49Z Run 51666874218: MG1 red on pausing-starts only, the test's: it read systemd's executor before the exec (hand run: the guard's own program always had its two capabilities). Fix committed, pushed once that run has ended.
- 2026-12-24T21:59Z Run 51666874218 ended: red in the memory group (MG1 pausing-starts) only. Pushed 79fa33b69 [integrity:memory]: run 51674179913.
- 2026-12-24T22:38Z Run 51674179913 [integrity:memory] green: MG1 passes whole (137 s). Memory group 15.7 min here, 13.8 min in the full run; sealing took 90 s then 174 s. base/memory-guard at 79fa33b69, ready for the coordinator; the account service's Release call still waits for T1305 and T1317.
- 2026-12-24T22:38Z Run 51674179913 read by the coordinator: 13 pass, 1 recorded (D2), MG1 whole. The last two commits (the pausing files in the image, the test's reading of the capabilities) are read and accepted.
  - The service is ready. It merges after the second outside reading (T1487) and after T1317, with the account service's call to it as the last commit.
  - The check of who is asking (os/peer) moves in that last commit too.
  - DL1 stays in the memory group: the longer run came from the sealing, not from the tests.
- 2026-12-25T00:18Z Last commit pushed (2509a0693), main merged with T1317: sign-out calls Release first (1 s at most), the leader check is os/peer's for guard and account service, MG1 checks the call, the verdict wants MG1 and DL1 to DL5. Full run 51692563554 (the branch's fourth base run) and accounts-root 51692563460.
- 2026-12-25T00:18Z The last change is read by the coordinator (2509a0693): a sign-out tells the guard first, so that what it had paused can end, and waits 1 s at most for it. The check of who asks is written once, for the guard and the account service.
  - Full run: 51692563554. After it only the second outside reading is left (T1487).
- 2026-12-25T00:18Z Coordinator read and accepted 2509a0693. For the next commit, not before: with no socket at all (pausing off) a sign-out writes nothing; the line stays for a guard that does not answer or says no (memory_guard.rs, its test, the README). At the merge: base/greeter uses check.rs's Real and leader(), base/direct-io changes own.rs beside the call.
- 2026-12-25T01:45Z Run 51692563554 green (88.4 min, the branch's fourth base run): MG1 passes on the built image, sign-out-told-the-guard included; DL1 to DL5 pass; verdict 75 results, 0 failed, 0 problems; memory group 14.3 min. accounts-root 51692563460 green. base/memory-guard at 2509a0693 is ready to merge; resting.
- 2026-12-25T01:47Z The full run on 2509a0693 (51692563554) is counted by the coordinator; the service's own test and the five of the desktop's limits pass on the built image.
  - Gemini reads the final code a second time, with the word at a sign-out and the shared check in it. After that it waits for the other outside reading (T1487).
- 2026-12-25T02:00Z The full run is counted: 252 pass, 6 recorded as on main, none failed. Gemini's second outside reading, of the final code, is in and checked against the code by the coordinator.
  - Six small points are taken and one question is to be answered by a trial; the rest is known or not so. They are written now and pushed once, together with what the other outside reading brings (T1487).
- 2026-12-25T02:04Z Points of the second outside reading taken, one local commit fde045d7b, not pushed (waits for the other reading, T1487). Next: the trial of point 7.
- 2026-12-25T02:05Z The local commit fde045d7b is read whole by the coordinator and accepted. A sign-out now has its own way to the guard, root's alone, and up to 32 at once are heard.
  - For the desktop nothing changes: its socket, the calls and the answers are as before. Left before the merge: the other outside reading (T1487), one push, one full run. The trial with data that does not compress is needed before pausing is switched on, not before the merge.
- 2026-12-25T02:48Z Point 7 tried on the aarch64 image, 8 GiB VM, pausing on. The result is with the coordinator; it is to be settled before pausing is switched on, and changes nothing as shipped.
- 2026-12-25T02:50Z blocked: Finished with pausing switched off, its full run is green. It lands after the second outside reading, which waits for the owner's answer in T1487. Its agent works on T1520.
- 2026-12-25T06:25Z MG1 red on the joint branch: little room, not the stall (1013 of 1024 MiB). Test load now 25 percent each, guard's line in the evidence: commit 26a7d6cd0, not pushed; all checks pass on the joint image in a 4 GiB aarch64 VM.
- 2026-12-25T06:31Z Two changes from the trials are read and merged on the joint branch: with pausing on, the guard's loop goes before ordinary programs, and the room counts what the memory put away last really cost.
  - MG1's load is now 25 % of the memory for each of three programs. Three of 30 % left 1013 MiB, and the rule pauses under 1024: that load was not a healthy one for that machine. The rule is unchanged.
- 2026-12-25T08:35Z Review's small points committed on base/memory-guard (not pushed): 49 unit tests, the two new ones red without their change, service-check and harness tests pass; the guest test's edits are not yet run on a machine (the test machine is busy with the trial).
  - Open before pausing is switched on: check the price of the moment with memory going into and out of compressed swap at the same time.
- 2026-12-25T08:36Z The small repairs after the last reading are read and accepted (OS coordinator, 2026-12-25). They join the pieces' joint branch (T1521) after its run in progress, where the image test tries them. The harness tests, which failed once on a busy machine, passed three times more for me.
- 2026-12-25T09:41Z Price of the moment, checked with memory going both ways: it does not reach 1 on a healthy machine (peak 0.68), but it can take about 1 GiB off the room and drop to 0 from one look to the next.
  - Smallest cure tried on the record, not built: count the compressed size, and take the moment's price only while little is being read back from swap. A runaway reads the same with it.
  - Still open before pausing is switched on.
- 2026-12-25T11:21Z T1520's measurement is done; the result is on T1520.
- 2026-12-26T11:58Z The second reading is in: nothing in what ships, which only watches. Three points must change before pausing is switched on; they are a task of their own (T1622).
- 2026-12-26T13:31Z blocked: The second outside reading is done. It lands with base/joint-1, after the last repairs there and a full run.
- 2026-12-26T15:01Z The joint branch is in its last full run before the merge (51965011710), with every repair of the readings in it.
- 2026-12-26T17:36Z unblocked
- 2026-12-26T17:36Z On main, and it only watches: pausing stays off until T1622's three points and the desktop's dialog (T1485) are done. MG1 passes in the full run with pausing on in the test.
- 2026-12-26T19:16Z assigned: os-coordinator
- 2026-12-26T19:16Z blocked: The first part is on main and only watches. What is left waits for T1622 (three points before pausing may be switched on) and for the desktop's dialog (T1485).
- 2026-12-27T03:25Z In the eighth joint branch's full run the guard's test ended in the middle: it listed a session and read a file of it after the session had ended. The test passes over such a session now. Every check it had reached was good.
