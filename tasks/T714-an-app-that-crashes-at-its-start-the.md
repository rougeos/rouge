---
id: T714
title: An app that crashes at its start: the launch is answered at once
status: done
owner: t714-kept-app
area: kit
created: 2026-12-23
updated: 2026-12-28T04:13Z
---

## Goal

An app that crashes while it starts leaves whoever launched it waiting for two minutes: the session bus does not learn that the start failed, and holds the call for its whole 120 s. To a person, a press on the app's icon does nothing.

Measured by the base system on the lab machine, 2026-12-23: the same for an error at once, a crash after 0.3 s and a missing program.

A way that works, tried there: when the app's unit fails, a small helper takes the app's name on the bus for a moment and ends. The bus then answers everyone who waits, 47 to 59 ms after an error at once and about 100 ms after a crash.

## Done when

- [x] An app that dies before it owns its name: the caller has an error within a second, on the image, and the launcher can say which app did not start
- [x] A kept app that crashes again and again still comes back by itself, and a press during that time starts it at once
- [x] The helper never holds the name when the app starts again, shown by a check with the two racing

## Log

- 2026-12-23T10:15Z started
- 2026-12-23T10:16Z Design sent to the coordinator, before code.
  - Read in our own start: an app has its name before any of its code runs. So a start that dies before that (Node, the native module, the declaration, the bundle's file) is the two-minute wait; an app whose code fails while loading has already answered yes, and nothing opens. The second needs its own change: the first launch answered once the app's code has loaded.
  - Proposed for the first: ExecStopPost= in the app's own unit instead of OnFailure= and a template unit. The manager starts the unit again only once it has ended, so the helper cannot race with the app, and there is no second unit to start. To be tried on a machine with a user manager.
  - The helper answers the held calls with an error of its own, com.rougeos.Launch.DidNotStart, naming the app.
- 2026-12-23T10:18Z OS coordinator: the trial again with ExecStopPost= in the app's own unit, on the lab PC (dev image c972fac7a, dbus-daemon, systemd 261), throwaway services, Type=dbus, a helper that takes the name and leaves.
  - It runs at every end and the waiting caller is answered: 44 ms for an error at once, 406 ms for a crash after 0.3 s, 43 ms for a missing program, 360 ms for a unit with Restart=on-failure and at each of its failures
  - A program that ends with 0 and never owned its name: SERVICE_RESULT is 'success', and the unit is inactive, not failed. Its caller is held just the same, and is answered in 49 ms. So the helper cannot decide by SERVICE_RESULT whether someone waits
  - It also runs after an ordinary stop (success, killed, TERM)
  - A start asked for while the helper runs is NOT run afterwards: a second call on the bus joins the first and gets its answer, and systemctl start ends with the old failure. A call after it is over starts the app as usual. So the helper must be short
- 2026-12-23T10:20Z The OS coordinator's trial holds for ExecStopPost=. One rule changed from it: the helper does not ask for the name after every stop.
  - After an ordinary close the bus may hold a launch for the start queued behind the stop (T579); a helper that took the name then would answer it 'did not start'.
  - So: nothing at an exit with 0, and otherwise the manager's times say whether this start ever had its name. Only one that never had it is answered for.
  - Writing step 1.
- 2026-12-23T10:24Z Step 1 is written on kit/t714-did-not-start (on T693's head), not compiled yet:
  - the app's unit runs kit-react did-not-start each time it stops (ExecStopPost=);
  - it answers what the bus holds with com.rougeos.Launch.DidNotStart and the app's id, only for a run that never had its name;
  - a start from a terminal reads the unit's times and says at once that the app did not start.
  - A check with a stand-in for the user manager (launches, not-started), and a job that also takes out each of the two rules. It goes on the build machine when T630's job has ended.
  - Now step 2: the first launch answered once the app's code has loaded.
- 2026-12-23T10:27Z Step 2 is written (cd2eef28b), not compiled yet: a launch that had the app started is answered once the app's code has loaded, with DidNotStart if it fails to, as taken after 10 s; if the process dies the bus ends the call.
  - The checks are launches not-started and loading. The job also measures how long a first launch waits, with and without this, for a small app and for Files.
- 2026-12-23T11:13Z Both steps pass on the build machine at 0de05d0ae: the cli's 54 tests, kit-core's 31 of launch, the whole launches part 124 PASS, 0 FAIL, 4 UNJUDGED (the container makes no other root).
  - The unit's program takes 17 ms, Node included. A failed load is told to its callers 1 ms after it.
  - With three of the rules taken out, 8 of the 9 new checks fail; the ninth is about none of them.
  - The time a first launch waits, before and after, was not measured: the session had been stopped before it, a fault of the job's script. It runs again as a job of its own.
- 2026-12-23T11:13Z The build machine refused the measurement: 14 GB free, 15 needed. Asked again every 15 minutes, for two hours.
- 2026-12-23T11:24Z The build machine has room again: the measurement is submitted (20261223-112410-ce31), at 100ce3683.
- 2026-12-23T11:25Z How long a first launch waits, on the build machine (12 rounds each, medians), answered at once and once the app's code has loaded:
  - the first frame: Files 65 and 64 ms, a small app 34 and 34 ms: the window comes as soon as before;
  - the call's answer: Files 22 and 55 ms, the small app 22 and 46 ms.
  - 'At once' is the same build with the wait's bound at 0. Sent to the coordinator, with the head 100ce3683 for its reading.
- 2026-12-23T11:40Z The coordinator's reading at 100ce3683: accepted, with two questions. Both are answered in the branch.
  - A start that is told to end while its app's code still loads (a sign-out, a quit) now takes back the launches the app was not handed, and answers them Ending: the sender sends its own again, to the next process. It answered them as taken before, and nothing opened.
  - Launches the app was handed (its thread has connected, though its code has not loaded to its end) stay answered as taken: the app may have acted on them, and sent again they would open twice.
  - What bounds the answers that wait: the rate every launch passes, 50 a second from all callers, so some 550 in the 10 s, of under 100 bytes each. Written beside the code and in opens.md.
  - Two checks more in the part loading (ended, given). main is merged (T693 and T712 are on it). A job is in line on the build machine: the whole launches and lifetime parts, then the two rules taken out in turn.
- 2026-12-23T11:42Z Refined before the check ran, at 747e8567f: the launches are taken back and answered Ending only when a stop signal ends the start.
  - When the person closes or quits the app while it loads, they stay answered as taken: sent again, they would open what the person just closed. A third new check says so (closed.unheld).
  - The check on the build machine is in line at that head. The review's prompt is written, masked, 169 KB; it is made again from the head that passes.
- 2026-12-23T12:03Z Checked on the build machine at 747e8567f (20261223-114232-2aa5): the cli's 54 tests, kit-core's 31 of launches, the parts launches and lifetime 162 PASS, 0 FAIL, 5 UNJUDGED.
  - Four of those are what the container refuses (another root, a user namespace). The fifth is lifetime on our compositor, which was not built there.
  - The three new checks fail when their rule is taken out: ended without the taking back; given and closed.unheld when Ending is said to all.
  - The head and one masked prompt for both outside readers are with the coordinator, and two checks for the image. No workflow run at this head yet.
- 2026-12-23T12:05Z main moved under the head (T661 changed the same functions of bus.rs): merged, e7a77f7ee.
  - Found while reading the two together, and corrected: the launches that wait as a process ends were settled by the closing's thread, while the serving thread closes the connection. In a narrow order the close came first and answered 'taken' for a launch nobody had. The serving thread settles them now, before it lets the name go.
  - The check is in line again at that head, with the part loading ten times more. The coordinator holds the readers until it passes.
- 2026-12-23T12:18Z The first outside reader's eleven findings (on 747e8567f), judged and answered in 4f2cca81b. The check at that head is not run yet.
  - Fixed: an answer in another thread's hand as the connection closes is waited for; the unit's times are read by one question; an open's sender waits 22 s, for both of its times; another run's failure is never told as this one's; the terminal's sentence is true of both causes; a serving thread that cannot start leaves no answer waiting; the helper takes 2 s at most and writes nothing while it holds the name.
  - Already settled at e7a77f7ee: launches answered as taken that should have been taken back.
  - Kept, and said why: a start whose code fails after the app had the launch is told as failed; the ten seconds bound the wait and do not choose the answer (the coordinator is asked to look at that one).
  - The systemd guarantee does not hold as assumed (read in its source, not measured): an app that dies within moments of owning its name is never seen as active. The test stays, for what it does tell: whether the start that was asked for had ended. A line is with the coordinator for the lab machine.
- 2026-12-23T12:30Z The head e7a77f7ee passed on the build machine: the cli's tests, kit-core's, the parts launches and lifetime, and the part loading ten times more (80 checks, 0 failed).
  - The second outside reading (of 747e8567f) is judged against 4f2cca81b. Fixed now:
  - a start that finds the app's name still held for a process that has ended waits for the bus to drop it, where it was refused;
  - an app's own unit fails at once when it cannot own its name, where it opened a window the manager would end;
  - a run that had started and then crashed is no longer told as one that never started, while its unit waits to be restarted;
  - the closing no longer ends on another thread's panic with the launches in hand;
  - a start by hand with no window asks the manager whether what holds the name is the app (no check in the container).
  - Not so in systemd 261's source: a restart that cannot begin its program keeps the older times. The unit leaves 'failed' again at each restart, and the program's times are forgotten at each start.
  - Next: the check of this head, then the prompt for the second look.
- 2026-12-23T12:49Z The coordinator started a hosted run with x86_64 on the head a554fa714: run 51336130156. The build machine's job for the same head is fifth in line; it is the one that takes the fixes out one by one.
- 2026-12-23T13:21Z The head a554fa714 passed on the build machine: the cli's 55 tests, kit-core's 36 of launches, the parts launches and lifetime (240 passed, 0 failed, 4 the container cannot judge), and the parts loading and not_started ten times more (170 passed, 0 failed).
  - Three of the new rules taken out one at a time: each time exactly its own check fails.
  - The hosted run 51336130156 is green on arm64 and macOS; x86_64 is building.
  - Not shown: anything against the real user manager. The start by hand with no window, and the image's script, have no check here.
  - The prompt for the second look is with the coordinator, for one reader.
- 2026-12-23T13:35Z The second look is in (12 findings) and the coordinator questions the shape: whether a launch succeeded is decided in several places. No further outside reading; the coordinator reads the next diff.
  - The change now under way:
  - the answer to the launches that wait is one value under one lock, moved by one function, the first move wins;
  - a failed import is told before its message is written;
  - every reply taken out is counted until it is sent;
  - the terminal's ten seconds are for a name to appear, and an unknown answer from the user manager is an error;
  - the helper writes nothing while it holds the name.
  - Open until the image shows it: whether the manager's times can be read wrongly for an app that ends at once after it took its name.
- 2026-12-23T13:44Z The answer to waiting launches is one value under one lock now, moved by one function; the first move stays. On the branch at 3f070156b, main merged in; its job is queued on the build machine.
  - A start with no thread or no name to serve with tells them that it did not start, and does not go on.
  - A failed import is told to the backend before its message is written, so a write that throws loses nothing.
  - A terminal's ten seconds count only the wait for a name; an unknown unit result is an error; a unit whose program could not begin is a failure, by its state.
  - The hosted run at the head before it, a554fa714, passed on both architectures and macOS.
- 2026-12-23T14:32Z The hosted run at 3f070156b passed (arm64 and macOS; x86_64 was not asked for): launches 189 passed, lifetime 57 passed, none failed, 4 not judged (the runner refuses what they need).
  - The new checks are among them: a failed import whose message cannot be written, a start with no serving thread, answers held in another thread, and three of a start from a terminal.
  - The build machine's job is running: ten repeats, and seven rules taken out.
- 2026-12-23T14:50Z The head to land is e3e53bb17, with the coordinator: 3f070156b, one comment, and main merged in.
  - The build machine's job passed: launches and lifetime 246 passed, none failed, 4 not judged; the two changed parts ten times more, 220 passed, none failed.
  - Seven rules taken out: exactly the seven checks written for them failed.
  - Not shown: anything against the real user manager; a start by the bus whose request for its name fails.
- 2026-12-23T15:01Z T625's repaired head and main are merged into the branch, and a hosted run with x86_64 is on it.
  - A file opened in an app that does not start now answers startFailed, and at once: when the app says so, and when its unit's run ends before it has its name. Before, the first was a refusal and the second took 10 s.
  - One new check holds both (launches.not-started.opened-from-another); its rules are still to be seen to fail.
  - An open can now take about 45 s at worst, 35 before, because the answer waits for the app's code; the documents say so.
- 2026-12-23T15:24Z The hosted run at 8e38ba4a2 failed in one test, so that head is not one to land: a file opened in an app that already runs and hangs was said to have no answer after 22 s. The test, from T625, wants under 16.
  - The fault is T714's, met in the merge: the wait for an open's answer had grown from 12 to 22 s for every app. The longer wait is only needed when the app is started for that file.
  - Fixed on the branch, not yet compiled: 12 s again for an app that already runs, 22 s for one being started. The test's limit is unchanged.
  - x86_64 did not run, since an arm64 test failed. A new run follows.
- 2026-12-23T15:25Z Main is merged on the branch with the fix. The push and the new run wait until the last part of the failed run has ended.
  - The job that takes the two new rules out waits for room on the build machine.
- 2026-12-23T15:26Z The fix is pushed with main and T625's last commit merged (abeac1ee7), and its run is started with x86_64 and macOS. In the failed run every other part had passed.
- 2026-12-23T15:27Z The failed run has ended. All its other arm64 parts passed: 190 launch checks and 59 lifetime checks, none failed.
  - The new check passed there: a file opened in an app that does not start is told startFailed after 24 ms when its unit fails, and after 4 ms when the app itself says so.
  - Five launch checks were not judged, four of them because the hosted machine lets no process make a namespace or a root of its own.
- 2026-12-23T15:27Z Correction to the entry before: four launch checks were not judged, not five, and all four for that one reason (private-tmp.real, serving.chroot, serving.chroot-sandbox, serving.own-namespace).
- 2026-12-23T15:28Z To settle before or with T850: the comment of openFile still says 35 s in all and 12 for the answer. For an app started for the file it is now 45 and 22. T850's branch has the corrected text.
- 2026-12-23T15:30Z The build machine has room again: the job that takes the two new rules out is started, on abeac1ee7.
  - The kit coordinator has settled two points: a start from a terminal may take 12 s to say that a running app hangs, and the comment of openFile comes with T850 unless this branch is pushed again.
- 2026-12-23T15:52Z The two new rules have each been seen to fail, on the build machine at abeac1ee7. As it is, all 12 checks of the part pass.
  - Without the app's own word that it did not start: the file's opener is told canceled, not startFailed.
  - Without the look at the unit's failed run: it is told only after 10 s, and the unit is started six times in place of once.
- 2026-12-23T15:54Z All of arm64 and macOS has passed at abeac1ee7, the hung-app test with it. x86_64 is building. The kit coordinator has the head and what is not shown.
- 2026-12-23T16:14Z The whole run has passed at abeac1ee7, x86_64 included: 190 launch checks there, none failed, and the hung-app test at 12.1 s. The kit coordinator has it in the next landing tree.
  - Still not shown: anything against the real user manager, the image script, and a start by the bus whose request for its name fails.
- 2026-12-23T16:54Z On main at a94452441. The apps coordinator is told of the revision, of openFile's startFailed and of com.rougeos.Launch.DidNotStart.
  - Still not shown: the real user manager and the image. That is the image's check.
- 2026-12-23T18:34Z Nothing is left to do here: it is on main, and the apps' coordinator was told. Closing it is the coordinator's. What no run of ours can show, the real user manager and the image, comes with the image's own checks.
- 2026-12-23T20:14Z blocked: the measurements on an image that holds it (the base system's side); the code is on main and nothing is left to write
- 2026-12-27T21:45Z blocked: On the image: it becomes a line in the image's delivery test (T2213).
- 2026-12-27T23:33Z checked: An app that dies before it owns its name: the caller has an error within a second, on the image, and the launcher can say which app did not start
- 2026-12-27T23:33Z unblocked
- 2026-12-27T23:33Z On the image: a launch of an app that crashes at its start is answered with the app's name, and the app starts again once it can. A line of the base's delivery test from its sixteenth on, seen red with its fault.
  - What is left has no check yet: an app that is kept running and crashes again and again, with a press in that time; and the helper beside the next start of the app. The manager runs the helper before it starts the app again, so the two cannot meet by design, but nothing shows it.
  - A small piece for a later agent.
- 2026-12-27T23:33Z assigned: kit-coordinator
- 2026-12-28T01:18Z assigned: t714-kept-app
- 2026-12-28T01:18Z started
- 2026-12-28T01:19Z Items 2 and 3 (t714-kept-app). Read in systemd's source, not yet measured: a start asked for while a unit waits for its restart is run at once from systemd 257 (the image has 261); 255, the version on GitHub's runner, leaves it until the timer. So the check needs a newer manager than the runner's. The restart counter is not reset by a good run. Plan sent to the coordinator.
- 2026-12-28T01:59Z Items 2 and 3: the check is kit/tests/ci/kept-app.sh, a new step of the unit job. Branch kit/t714-kept-app at 0371684b7.
  - Trials on hosted arm64: clean 21 passed, 0 failed (23 s with the container's boot); the faults detached helper, no ExecStopPost, no Restart and no press each turned their lines red.
  - Both items hold under systemd 259. Found: a good run does not clear the manager's restart count, so a later crash waits 30 s before the app comes back by itself (a press still starts it at once). Written in app-lifetime.md with a proposed fix, not built.
  - The kit run is started.
- 2026-12-28T02:36Z checked: A kept app that crashes again and again still comes back by itself, and a press during that time starts it at once
- 2026-12-28T02:36Z checked: The helper never holds the name when the app starts again, shown by a check with the two racing
- 2026-12-28T02:36Z Items 2 and 3 are shown, at 0371684b7 on kit/t714-kept-app (main merged in).
  - Run 52206145437 passed on arm64 and x86_64: kept-app 21 passed, 0 failed on each, 23 and 22 s in the unit job.
  - Faults in hosted trials, each turning its own lines red: the helper detached, no ExecStopPost, no Restart, no press.
  - Left open: a good run does not clear the manager's restart count (fix proposed in app-lifetime.md, not built). A call reaching the helper after it answered the others is told NoReply, as documented.
  - With the coordinator for landing.
- 2026-12-28T04:13Z done

## Result

On main (daccc5323). An app that dies at its start says so within a second; one that is kept running comes back by itself after repeated crashes, and a press on its icon does not wait. Shown against a real service manager in the framework's checks.
