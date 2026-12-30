---
id: T878
title: Session: one call to sign out, restart and shut down
status: done
owner: t878-question
area: os
created: 2026-12-23
updated: 2026-12-29T23:34Z
---

## Goal

The desktop can sign a person out, restart the computer and shut it down, with one call to the base.

Today it can do none of the three. Only root can sign a person out, and a restart asked from the login service can be held up by any program of any account.

Asked by the desktop for the question before a session ends (T858, T859), and needed by any menu with Sign Out in it.

What it must hold to:
- The choice of the person at the screen counts. No line of an app, theirs or another account's, holds it.
- What the system itself must finish holds it: firmware being written, for one. The answer says what it is.
- The screen changes at once and the closing goes on behind it (D404).
- Every person's folder is closed whole before the power goes.
- Only the desktop's own programs may ask, never a sandboxed app.

It runs with privilege and any program can reach it, so both outside harnesses read it before it merges.

## Choice

What should a restart or a shutdown do while someone else is signed in too?

Their programs end with it, and anything they had not saved is lost.

- **Say who, and let the person at the screen decide.** For example: "Marie is signed in and is copying 214 photos. Restart anyway?" Someone who is not an administrator can still restart a shared computer. They could hold the power button in any case.
- **Ask for an administrator's password.** Safer for the person who is away. It stops a child, or a guest, from restarting the family computer the proper way.
- **Refuse until the other person signs out.** Nothing is lost, but if they are away only the power button is left.

A firmware update being written always holds a restart, whatever you choose here.

1. Say who, and let the person at the screen decide (Recommended)
2. Ask for an administrator's password
3. Refuse until they sign out

## Answer

- 2026-12-26T08:47Z option 2: Ask for an administrator's password; (Or biometric auth). Also, we can just say "Marie is signed in", no need to describe what they're doing.

## Done when

- [x] One page of design: where it lives, who may call, the answers, what happens with a second person signed in; read by Kit before any code
- [x] The owner has said what a restart does while another person is signed in
- [x] Built, read by both outside harnesses, and tested on the image: each of the three, with a line of the person's, a line of another account's and one of the system's

## Log

- 2026-12-23T15:02Z started
- 2026-12-23T15:05Z The design page is written, ready for the coordinator and then the desktop to read.
  - A small service without privilege checks who asks and what the system must finish, then hands a restart to the login service and a sign-out to the account service.
  - For a restart nobody is signed out until the login service has accepted it.
  - For the owner: what a restart does while someone else is signed in. The page recommends saying who it is and letting the person at the screen decide.
- 2026-12-23T15:06Z The page is shortened to one page and sent to the coordinator.
- 2026-12-23T15:06Z asked: What should a restart or a shutdown do while someone else is signed in too? Their programs end with it, and anything they had not saved is lost. - **Say who, and let the person at the screen decide.** For example: "Marie is signed in and is copying 214 photos. Restart anyway?" Someone who is not an administrator can still restart a shared computer. They could hold the power button in any case. - **Ask for an administrator's password.** Safer for the person who is away. It stops a child, or a guest, from restarting the family computer the proper way. - **Refuse until the other person signs out.** Nothing is lost, but if they are away only the power button is left. A firmware update being written always holds a restart, whatever you choose here. (1: Say who, and let the person at the screen decide (Recommended); 2: Ask for an administrator's password; 3: Refuse until they sign out)
- 2026-12-23T15:06Z OS coordinator: the design page is read and accepted.
  - A small service without privilege checks who asks and what must finish first. It never closes a folder or restarts by itself.
  - For a restart, the login service accepts first and the folders close as part of the shutdown. Nobody is signed out for a restart that is then refused.
  - It answers every program of the person at the screen, never a sandboxed app. The task said 'only the desktop'; the system cannot tell the desktop from the person's other programs, and nothing is gained by pretending.
  - The question on a second person signed in is in the owner's inbox. Everything else can be built before the answer. Both outside readings before it merges.
- 2026-12-23T15:07Z Accepted by the coordinator. Next for T878: the two trials on an image (the rule for this one user, and a folder closing in time with a program that ignores the end), after T863's first stage.
  - Follow-up written on the page: a folder that would not close before a restart is told at the next sign-in.
- 2026-12-23T15:09Z OS coordinator: the desktop's coordinator read the page and the answers fit their dialog. One addition: the call stays open after 'begun' and answers a second time if the sign-out or the restart fails, so that nobody is ever stuck behind the covered screen.
- 2026-12-23T15:10Z Two additions from the desktop's coordinator, both accepted.
  - The call stays open after Begun and answers Failed if the sign-out or the restart does not go on, so nobody stays behind the cover. The page will give the longest time for each call; tests: a sign-out and a restart that are made to fail.
  - The lines of the person's own apps are not in the answers: the desktop reads them and asks first. On the page now.
- 2026-12-23T15:42Z The page now says how long a cover can stay after Begun: 45 s for a sign-out, 30 s for a restart or a shutdown.
  - The call stays open, and a last reply says Failed when it did not go on. The two cases where nobody can tell are named, with their time.
  - Read in the source, not run yet.
- 2026-12-23T15:48Z The polkit rule holds, tried against the image's own login service in a container.
  - One user without privilege can restart and shut down past a full block, with someone else signed in, and with both at once. It can start the sign-out's unit, and no other. Everyone else is refused.
  - A restart that is taken back is signalled after 5.3 s. If the login service dies meanwhile no signal comes, so the service needs its own limit of 10 s.
  - Still to try, on an image: that a restart closes a folder in time when a program ignores the order to end.
- 2026-12-23T15:51Z Pushed to base/leave: the test LV1 alone, before any code of the service.
  - A restart is asked while a person is signed in, with a program that ignores the order to end, one that takes 3 s to save, and 150 MB just written. The folder must close within 30 s with nothing lost.
- 2026-12-23T16:30Z First run of the restart test red (51373882009): the test, and a finding about today's image.
  - The image: nothing was lost and the folder closed cleanly, but 90 s after the request. The program that ignores the order to end got systemd's full 90 s, and the account service only begins to close the folder once all the person's programs are gone. Its own rule of 5 s and then by force does not apply at a restart.
  - The test: the 150 MB were never written (the image has no runuser), and the check said whole when it compared nothing with nothing. The 30 s limit was my guess and contradicts the page.
  - Next: the test repaired, with a timeline. No repair of the image before that is read.
- 2026-12-23T16:49Z Pushed the repaired restart test, with main merged; the run names LV1 only.
  - It now writes the 150 MB for real, checks that they are there, and prints a timeline: who was told to end and when, when the folder closed, when the machine went down.
  - Its limit is what the units allow today, 120 s for the person's programs and 10 s to close. Whether 90 s is acceptable is a question of its own, after the timeline.
- 2026-12-23T16:51Z Direction from the coordinator: a restart follows the same rule as a sign-out. The limit goes into the person's service manager and user@.service, not into the account service, and the number is proposed from the new timeline.
  - Read meanwhile: nothing in the image sets that limit today, so systemd's 90 s and 120 s hold. The compositor has 10 s of its own, the test session's unit 20 s.
- 2026-12-23T17:27Z The restart test passes on the image, now with the 150 MB (run 51386220567): nothing lost, folder closed 92.3 s after the request, login again after 109 s.
  - The program that ignores the order to end wrote until 92.0 s, without a gap.
  - The test's own timeline came out empty: awk rounded its zero by an hour. Repaired in the test, not pushed. So when each program was told to end is not known from this run.
  - Now: a trial in a container of the stop limits I will propose, with today's limits as the control. Nothing in the image changes before the coordinator has read it.
- 2026-12-23T17:41Z Proposal for the stop limits, tried in a container with the real login service. A draft only; nothing in the image has changed.
  - Each program gets 5 s, as at a sign-out. A program in the login session itself gets 5 s too. All of a person's programs together get 30 s.
  - With them, a program that ignores the order is gone after 5.0 to 5.2 s, and one that needs 3 s to save is not cut. The folder can be closed after 15.3 s even if the compositor also ignores the order.
  - With today's limits the same trial takes 90.2 s, and 100.5 s with the compositor.
  - A unit that states 70 s of its own is ended at 30.2 s.
  - Waiting for the coordinator to read it.
- 2026-12-23T23:27Z The coordinator read the draft and accepts the three limits: 5 s, 5 s and 30 s.
  - Now: commit on today's main, one push for LV1, then the timeline.
  - Then: what the 5 s means for a container of a dev environment (written, not built), and the service itself.
- 2026-12-23T23:52Z The three limits are on the branch; the run for the restart test is going.
  - A check would have gone blind: it failed a user manager's stop over 15 s, which only the old 90 s could reach. Its mark is now 4.5 s, tried with a planted fault (5.4 s, caught) and with a unit held to 3 s (3.5 s, passes).
  - Containers of a dev environment, tried with Podman 6.2.1: they keep their own stop time, 10 s by default, and at most 30 s.
  - Their monitor has only our 5 s, and with it goes what the container prints. A longer limit for the monitor goes with the environments' own work; the page says so.
- 2026-12-24T00:32Z The limits work on the image (run 51464985326, LV1 passes): after a restart is asked for, the folder is closed at 6.3 s. It was 92.3 s before.
  - 0.9 s: both programs are told to end. 3.9 s: the one that saves has saved, not cut. 6.0 s: the one that ignores the order writes its last line and is ended by force.
  - 6.1 s: the account service begins to close. 6.3 s: folder closed, nothing lost, the 150 MB whole. 14.9 s: the next start's kernel. 25 s: login.
  - The run took long: 45 min for the image, 13.5 of them for the framework's native module, which main's merge had made new.
- 2026-12-24T00:34Z For the performance review: what the build after main's merge made again (run 51464985326 against 51386220567, from their logs).
  - 34 elements built, 1,749 s of building in all; the run before built 5, all of them the image itself, 328 s.
  - The longest: the framework's native module 751 s, the compositor 198 s, the system helper 92 s, the portal 91 s, the App Store's service 68 s, the initramfs 61 s, the skeleton 43 s, the speaker service 32 s. The image itself is 246 s in both.
  - All of these come from main, so a run of main had made them or was making them. Why the branch did not get them from the cache is not looked into.
- 2026-12-24T00:51Z The service rouge-leave is written: afb3a4944 on base/leave, pushed with main merged. A run is going for its image test (LV2), the limits and their guard.
  - 15 tests of its own pass. In a container with the real login service every call answers as designed: a restart that is taken back is said after 5 s, a sign-out that hangs after 45 s.
  - That trial found one fault that the tests had missed: the login service answers with nothing where its description promises an error, and every restart would have been called failed. Repaired, and the tests now answer as it does.
  - The script of LV2 ran in the container too, with a stand-in for the account service.
- 2026-12-24T01:32Z The service has been read, and the round of changes is made on the branch. It is not pushed: the first run is still going.
  - The name is com.rougeos.Leave. The contract is on T933, for the desktop's menu.
  - Everyone else with unfinished work is named, also when only their programs are left.
  - Connections that say nothing no longer keep the person at the screen out (tried with four other accounts, 16 connections).
  - 21 tests of its own pass. The image test's script passes in a container with the real login service and a stand-in for the account service.
  - That script had two faults, both repaired: it could call a missing file whole, and its sign-in could come before the sign-out had begun.
- 2026-12-24T01:32Z For the plan of the dev environments: the units that run one have to state their own TimeoutStopSec, because 5 s is short for a database.
  - At most 30 s, and those are shared by all units that stop one after another.
  - The comment in 50-rouge-user-stop.conf says so now.
- 2026-12-24T01:46Z The service's first run on the image (51476908076, at 21f217ac1): everything is green but LV2, the service's own test.
  - LV1 passes again: the folder is closed 6.3 s after a restart is asked for. The guard on a user manager's stop holds: 3.2 s at the slowest, its mark is 4.5 s.
  - In LV2 the service answered as designed to every caller, and a restart with two people signed in stopped it after 0.4 s and the account service after 0.7 s.
  - What was not as wanted, and why:
  - An account service that stands still altogether: the answer came after 25 s as "failed", not after 45 s as "not yet". It is true: polkit asks that service about groups, so the sign-out is never started. The test and the document now say so, and a sign-out that only takes long is a case of its own.
  - The sandboxed app did not start: a session at the screen has a capability that bwrap refuses. The test takes it away first.
  - Ann's folder was already closed at the restart. The likely cause is the test's own race, repaired in this push; the next run has to show it.
  - Two counts were wrong in the test: root's own session, and the restart that was taken back.
  - Pushed: 47b88ec9b, with the round of changes from the readings. A run is going for [accounts] and [integrity].
- 2026-12-24T01:49Z The stop limits land first, on a branch of their own: base/stop-limits at 1b536485a, from today's main.
  - Why: the service rouge-leave waits for the owner's answer, and the limits do not. T1136 (limits for start, sign-in, restart, shutdown) waits for exactly these.
  - In it: 5 s for each program, 5 s for a program in the login session itself, 30 s for all of a person's programs; the restart test LV1; and the guard on a user manager's stop. Nothing of the service.
  - A full run is going: 51485791812.
  - The coordinator has read the service's round (47b88ec9b) and accepts it. Its second run is still going (51485400818). After the limits have landed, base/leave merges main and holds the service alone.
- 2026-12-24T01:50Z The three stop limits, LV1 and the guard on a user manager's stop go first, on a branch of their own (base/stop-limits), since only the service waits for the owner's answer. The difference is read by the coordinator and accepted; it lands when its full run is green.
- 2026-12-24T02:42Z Both runs are green.
  - The service (51485400818, base/leave at 47b88ec9b): LV2 passes, every line as wanted.
  - The sandboxed app is refused on the image too, and the restart closes both people's folders with nothing lost: rouge-leave stops after 0.5 s, both folders are closed after 0.9 s.
  - An account service that stands still: "failed" after 25.1 s, and nothing happens later. A sign-out that takes 50 s: "not yet" after 45.1 s, and it happens.
  - base/leave rests now until the owner's answer; no further run before that.
  - The limits (51485791812, base/stop-limits at 1b536485a, the full run): everything passes.
  - LV1: the folder is closed 5.9 s after a restart is asked for. The slowest stop of a user manager in the guard's part was 3.2 s, its mark is 4.5 s.
  - On aarch64 the image is built and linted; the timing tests run on x86_64 only.
  - It merges into today's main without a conflict. Waiting for the coordinator to land it.
- 2026-12-24T02:44Z checked: One page of design: where it lives, who may call, the answers, what happens with a second person signed in; read by Kit before any code
- 2026-12-24T02:48Z The three limits, LV1 and the guard are on main (0dec41368).
  - base/leave has merged main (ec2e7d056, not pushed) and holds the service alone: the service, its rights, its user number and LV2.
  - Checked after the merge: the service builds, its 21 tests pass, and LV2's script gives every line as wanted in a container with a stand-in for the account service.
  - Not run on an image since the merge: that is the full run, after the owner's answer.
  - At the service's landing, base.yml's branch line goes back to main alone.
- 2026-12-24T05:03Z For the merge: its units need the line SystemCallFilter=~@aio (T1228), or the checker refuses them.
- 2026-12-24T07:11Z main's run 51519454364 was red on LV1 alone, by the test's own mistake; nothing was lost.
  - The program's 182 lines were all there and in order. One had no time beside its number: the order to end goes to every process of the unit, and it ended the `date` that was writing it.
  - Tried apart, 40 programs told to end 30 times each: 35 lines of 2,864 without a time, none missing. With bash's own clock none of 3,719. The script uses that now.
- 2026-12-26T08:47Z answered: option 2 (Ask for an administrator's password); (Or biometric auth). Also, we can just say "Marie is signed in", no need to describe what they're doing.
- 2026-12-26T08:49Z checked: The owner has said what a restart does while another person is signed in
- 2026-12-26T08:49Z The owner's answer is D422: with someone else signed in, a restart or a shutdown asks for an administrator's password, or a fingerprint where the computer can check one.
  - The question says "Marie is signed in" and nothing of what they are doing. So the service no longer sends another person's lines, only the names.
  - What changes in the service: one step that checks an administrator. How the password reaches the check is designed first, on the page.
- 2026-12-26T09:04Z The page has the owner's answer (D422) in its section 6, for the coordinator to read. No code yet.
  - Proposed: polkit asks, the desktop's compositor takes the password, and the account service checks it as it does for the lock screen. The service that restarts the computer never has the password; it only hears yes or no.
  - Any administrator's password will do, signed in or not. The question names who is signed in, and nothing of what they do.
  - Tried with the image's own polkit in a container: only an administrator counts, the yes is good once, and the question goes away with whoever asked. The sign-in screen can ask in the same way.
  - It has to wait for the sign-in screen's branch, and for the waits after wrong passwords (T1307).
- 2026-12-26T09:06Z The page's section 6 (an administrator's password with someone else signed in, D422) is accepted, and the desktop's coordinator has read it and takes it.
  - polkit asks, the account service checks the password, and the service that restarts the computer hears only yes or no.
  - First stage, being built now: sign out, restart and shut down with nobody else signed in. With someone else signed in, the answer names them and says that an administrator is needed; nothing happens.
  - Second stage: the password step. It needs base/joint-1, T1307 and T1516 first.
- 2026-12-26T09:16Z Stage 1 is written on base/leave (7725d3009), on today's main. Not pushed: it waits for another run to end.
  - With someone else signed in, a restart and a shutdown say that an administrator is needed, with the names, and do nothing. No parameter goes past that.
  - What the others are doing is not read any more, and is in no answer.
  - Alone, the person signs out, restarts and shuts down as before.
  - 21 unit tests pass, and the image test's script passes in a container with stand-ins: 33 of 33 lines.
  - The rule that gives the service its rights stays as it is: the login service takes the person's own session for someone else's, so it would refuse every restart without it (tried).
  - The interface is in the desktop's task, T933.
- 2026-12-26T09:17Z The first stage is written and read by the coordinator, on base/leave (7725d3009). Its full run comes after T863's.
  - With someone else signed in, a restart and a shutdown answer with the names and do nothing. No parameter of a call goes past that.
  - What other people's programs are doing is no longer looked at, and is in no answer.
  - Both outside harnesses read this form before it lands: the first reading has begun, the second waits for its harness (T1487).
- 2026-12-26T09:47Z Review points repaired (af50aef0c), pushed; the full run is 51930269749.
  - 23 unit tests pass, and the image test's script gives all 34 lines as wanted in a container.
  - That test now counts the real starts of the sign-out's unit: with systemd's limit back in place it fails, as it should.
  - Nothing of stage 1 has run on an image before this run.
- 2026-12-26T10:47Z The full run 51930269749 of stage 1 is read: every job green but one test, G8, which is not of this change.
  - LV2 passes on the image, every line as wanted. The restart stopped the service after 0.4 s and closed the person's folder after 0.7 s, with nothing lost. LV1 and every time limit pass.
  - G8 found a core dump of Files, in the step that takes the desktop away under it: the crash T1583 describes, whose repair is in the twenty-fifth desktop. This branch had the twenty-third.
  - main is merged into the branch, with that desktop. It is pushed once main's own images are built.
- 2026-12-26T12:14Z Second reading's points: repaired in the worktree, not committed yet.
  - 25 unit tests pass, and LV2's script gives all 40 lines as wanted in a container.
  - "Begun" for a sign-out now waits until the service manager has taken the job, and the end is read from the unit's state, not from systemctl's words.
  - Still running: the step with the firmware line 30 times on a busy machine (it was once asked too early, a fault of the test), and a wrong version that LV2 must catch.
- 2026-12-26T12:40Z The last reading's two points are in the worktree: an answer counts only from a helper that ended well, and the tests read every reply from the socket, with its end.
  - The unit tests' time limits were too tight for a machine under load (they run in the image's build): they now judge by the reply.
  - Waiting for the shared build machine since about 04:14: load 30 to 99 on 9 processors, and the Mac's swap nearly full. Left to run: the whole suite, two broken versions, LV2's script once more. Then the commit.
- 2026-12-26T13:15Z Unit tests: 25 of 25 pass on a machine that stood still for up to 14 seconds. A version that never writes the last reply fails 15 of them.
  - LV2's script on the final code has not run yet: its container never came up on the overloaded build machine, held a heavy slot for 29 minutes and was stopped. Queued again; it now gives up after five minutes.
- 2026-12-26T13:22Z Committed on base/leave, not pushed: 38167bea8, both readings' points repaired.
  - 25 unit tests and the source checks pass, and each of the two new unit checks fails on a version without its repair.
  - Open on this commit: LV2's script, whole, in a container. It is queued for a heavy slot.
- 2026-12-26T13:30Z Pushed to base/leave: 38167bea8, read and accepted by the coordinator, and 333e5243a, which asks for LV2 alone. Run 51954580847.
  - Nothing of this task runs on the build machine any more. After a green LV2 the branch rests until base/joint-1 is on main; then main comes in and the full run goes.
- 2026-12-26T14:07Z LV2 on 333e5243a (run 51954580847) is red on one point; all 39 answers are as wanted.
  - The last restart happened, but the service did not note it as taken: it can be stopped before the login service's answer reaches it, when no program delays the restart. The caller then hears nothing instead of "begun". Older than today's repairs; the earlier run had the luck of the order.
  - Repaired on top: the service's stop waits 0.2 s. LV2 now shows which of the two came first. Pushed with LV2 alone.
- 2026-12-26T14:08Z Correction: LV2 judges 42 lines of the calls, not 39, and all of them were as wanted. The repair is 7cfaa9905, its run 51958828285.
- 2026-12-26T14:08Z The coordinator accepts the repair of 7cfaa9905 (the service waits 0.2 s when it is stopped, so that an answer on its way still arrives). What it covers is small: the restart happens either way, only the word "begun" could be lost.
- 2026-12-26T14:36Z LV2 is green on 7cfaa9905 (run 51958828285): all 42 lines of the calls, both restarts noted as taken, nothing lost.
  - The cause is as thought: in the journal the service is told to stop first, and the line "taken" follows up to 396 ms later.
  - So the 0.2 s of the repair are too short by themselves. It held because the whole stop took 640 ms on that machine.
  - Proposed to the coordinator: the service itself waits, when it is told to stop, until an order under way is answered. Not written yet.
- 2026-12-26T14:45Z Committed on base/leave, not pushed: e29512fab. The wait at a stop is in the service now, and the fixed 0.2 s are gone.
  - Told to stop, it ends at once, or after the answer to an order under way, two seconds at the most.
  - The service's code: 49 lines more, 4 fewer. The unit is as it was before the fixed wait.
  - 28 unit tests pass, three of them new; each of three broken versions fails the test meant for it.
  - LV2 has not run on it: it is judged in the full run, after base/joint-1 is on main.
- 2026-12-26T14:45Z The wait at a stop is in the service now, and the unit's own fixed wait is gone (e29512fab, read and accepted): told to stop, it ends at once unless an order has no answer yet; then it passes the answer on first, two seconds at most. It rests until the joint branch is on main, then has its full run.
- 2026-12-26T18:14Z blocked: Finished and accepted. In the joint branch, whose full run is under way (51987783958); closes when that lands.
- 2026-12-26T19:21Z The joint branch's full run is read (51989069045): 316 results, 306 pass, 6 recorded, 4 red, all four in the desktop's test group and all for the checks' own expectations: the sign-in screen's password field, and windows that now come back after a sign-out. The checks are changed to look for exactly that; their group runs once more, then the branch lands.
- 2026-12-26T20:38Z Stage 1 is on main: sign out, restart and shut down in one call; with others signed in it names them and asks for an administrator. Its three tests pass on the image. Codex did not read the security parts, Gemini and a fresh Claude reader did.
  - Left: stage 2, the administrator's password in the desktop's own dialog.
- 2026-12-26T20:40Z blocked: Stage 1 is on main. Stage 2, the administrator's password in the desktop's own dialog, waits for the lock screen's last points (Kit's T1516).
- 2026-12-28T10:19Z unblocked
- 2026-12-28T10:19Z Stage 2 can be built, and could have been since 2026-12-26: the lock screen's part it waited for (T1516) was done that day. The reason on this task was not looked at again; that is the coordinator's slip.
  - It is built once for four callers: a restart with others signed in, the switch for one's own app data (D534), and forgetting another person's network or Bluetooth device (D465).
- 2026-12-28T10:20Z started
- 2026-12-28T10:24Z Stage 2: the design page is written and with the coordinator; nothing is built.
  - One part of ours asks for all four callers: the account service, over the compositor's own connection. It replaces the way through polkit.
  - It needs the words between people (T1940) on main first. Next: the coordinator's reading, Kit's half, both outside readings.
- 2026-12-28T10:44Z The design is written and read by the coordinator (not public yet): the account service puts the question to the desktop in front, over the line they already have.
  - One yes for one thing. A yes needs the right password and the question still on the screen.
  - Wrong tries are counted for each pair, the person at the screen and the administrator, so nobody can shut an administrator out of their own account.
  - Both outside readers have it now. After them the lines go to Kit, whose half is the look.
- 2026-12-28T10:49Z The page is read by the coordinator and with both outside readers; it does not change until they are through.
  - Settled: the desktop in front asks; one count of wrong tries for each pair, with the waits of the lock; one question at a time; a minute's pause after three that the person declined.
  - The person can tell the real question from a copy by the key that no program can take, as at the lock. That is for Kit's look with the owner.
  - To change on the page then: Networks and Bluetooth say not_administrator, also where nobody could be asked; a question that stands when a change between two people begins ends as declined.
  - The example lines are written, 46 of them, and hold to the line's limits. Next: T1940's author reads them.
- 2026-12-28T11:12Z Stage 2: both outside readings are in and judged; the design page and the example lines are corrected. Nothing is built.
  - Wrong tries are now counted once for each account that asks, not for each pair, and kept on the disk.
  - The service keeps the question's states and limits, and both sides hear every end from one closed list.
  - A restart that was allowed is void after any lock, sleep or change of person.
  - T1940's author agrees with the lines and takes the version and the longer line into their piece. Next: the lines go to Kit, then code.
- 2026-12-28T11:15Z Second stage: the design is corrected by both outside readings, and the exact lines are with Kit for objections. The code begins after Kit's answer and T1940's next piece.
- 2026-12-28T11:15Z The design is accepted. One change: after a yes the next question may come at once; after every other end it waits 5 seconds.
  - The lines are with Kit. The code begins when Kit has answered and T1940's piece 4b is pushed.
- 2026-12-28T12:58Z The desktop's coordinator agrees to the lines between the session service and the desktop for an administrator's yes, as written.
  - A question that is open when the screen locks is declined first, and then the screen locks.
  - Until both halves are there, Restart with somebody else signed in stays a notice with one button.
  - It is built after the change between two people (T1940) is on main.
- 2026-12-28T12:59Z Kit's half has its task: T2380, the question that wants an administrator's password. It is built after T2315 is on main.
- 2026-12-28T13:01Z The desktop's half is T2380.
- 2026-12-28T22:33Z The desktop has begun to plan its half of the administrator's question (T2380), against the agreed lines and a stand-in.
  - Our half begins when the change between two people is on main.
- 2026-12-29T00:07Z The change between two people is on main since the twenty-second joint branch (463cddb27f), so our half of the administrator's question begins: first the account service's part, then the leave service's.
  - The base's part of Restart and Shut Down on the sign-in screen (T2455) goes with it: the words for the desktop first.
- 2026-12-29T00:13Z The account service's part of the administrator's question is begun on base/admin-question: the question's states, limits and counts, its socket, and the app data switch as the first that asks.
- 2026-12-29T00:31Z The words for Restart and Shut Down at the sign-in screen (T2455) are written, for the coordinator to pass on. The account service's part compiles, and its first tests against a stand-in for the compositor run.
- 2026-12-29T00:42Z The account service's part of the question works against a stand-in for the desktop: 23 tests of its own, the service's other 445 still pass. Each rule is being taken out once to see its test fail. Then it is read.
- 2026-12-29T01:04Z Restart and Shut Down at the sign-in screen, the leave service's part (T2455): written with its examples file and an addition to the image test LV2, for the coordinator to read. The question itself passes its unit tests; each of its rules is being taken out once to see its test turn red.
- 2026-12-29T01:25Z The account service's half of the question for an administrator's password is read by the coordinator: approved, with one change.
  - A password that is typed just before the two minutes are over is to count, also when its check takes longer. After that change it goes to both outside readers. Everything is local until they have answered.
- 2026-12-29T01:27Z Sign-in screen's Restart and Shut Down: review points repaired, and a new image check O37 that the account service's stop waits for a sign-in that is opening its folder. Not run on an image yet.
- 2026-12-29T01:44Z Our half of the question for an administrator's password is finished in its first form, and read by the coordinator. The whole suite of the account service is green: 474 tests.
  - New since the last entry: a password typed in time counts, however long its check takes.
  - Both outside readers have it now. Beside that, it is being tried with the desktop's real code for the question.
- 2026-12-29T01:46Z The question for an administrator: the account service's own code and the desktop's compositor have run together, without an image. All 15 steps pass: yes, wrong password, no, lock, somebody else in front, the longest list of names. Still to come: the same on an image.
- 2026-12-29T01:47Z Both halves of the question ran together for the first time: the account service's own code and the desktop's real code, without an image. All 15 steps passed.
  - Among them: a wrong password and then the right one, Escape, a lock with half a password typed, somebody else in front, and the longest question.
  - The accounts were made up, so nothing is said yet of a real folder or of the system's own units. That needs an image.
- 2026-12-29T01:56Z Both outside readers have read our half of the question. At its core they find it right: no yes reaches another asker or counts twice, and nobody guesses faster here than at the lock.
  - To repair: a yes that crosses a computer going to sleep in that very moment, and the order of two messages when somebody else comes forward while a question stands.
  - One worry was tried on a real login service and does not hold: a lock is noticed.
  - Smaller points and four tests that judged too little are repaired with it.
- 2026-12-29T02:37Z The desktop's question: review points repaired, one commit on base/admin-question (local). Whole suite green: account service 481 passed (91 root tests not run here), the shared crate 59 and 2, leave service 37, check-sources 37 of 37 run. Next: the desktop's trial again on this head.
- 2026-12-29T02:38Z The question's two halves together, without an image: the service of the new head against a copy of the desktop's compositor, all 15 steps pass. The limits of 2 and 10 minutes are not waited out there; the unit tests move the clock.
- 2026-12-29T03:23Z Second stage, the third piece is being written: the leave service has an administrator asked at Prepare.
  - The question's own side has its review points repaired and is merged with the sign-in screen's step (local, 0e5f83abac).
  - The interface of the leave service is written down as com.rougeos.Leave.varlink; its tests are green, and each new rule is being taken out once.
- 2026-12-29T04:22Z The red side of O37 did not come out red: part O passed whole on the image with the planted fault (52438909049). The agent looks for the reason before the branch goes further.
- 2026-12-29T04:28Z Second stage, third piece (the leave service asks at Prepare): written, not finished, one local commit marked so on base/admin-question.
  - Left: ten of 26 rules to be taken out once, the whole suites, four tests, a run on an image and a reading.
  - This agent ends here; the work goes on with a new one, with a hand-off page.
- 2026-12-29T04:43Z Third piece taken over by a new agent: the leave suite whole, the rules taken out that are left, four tests.
- 2026-12-29T04:44Z assigned: t878-question
- 2026-12-29T05:43Z Third piece: suites green (leave 56, accounts 483, shared crate 61), every new rule seen to turn its test red, the sign-in screen's last test change merged. Local; next: the coordinator's reading, an image run, both outside readings.
- 2026-12-29T05:44Z The third piece, an administrator is asked at Restart and Shut Down, is read whole by the coordinator, with its tests: no change wanted.
  - A yes counts for one call, for the people it named, on the connection it was asked for, and ends at a lock, a sleep or a change of who is in front.
  - Every rule was taken out once and turned a test red. The readings that a service like this needs come next, then an image.
- 2026-12-29T05:58Z The third piece: review points are being repaired. Then it goes into an image.
- 2026-12-29T06:15Z Leave service: review points repaired and tested, committed on the work branch, not pushed. Leave, peer and accounts tests pass.
- 2026-12-29T06:16Z Review points repaired, each with a test that fails without the repair, and read by the coordinator.
  - Next it is joined with the twenty-fifth image and tried there.
- 2026-12-29T06:43Z base/joint-25 merged into base/admin-question (a37761fda8, local, not pushed): accounts, leave and peer suites and check-sources pass.
- 2026-12-29T08:23Z In the twenty-fifth image, which gets its full run once the twenty-fourth is on main.
- 2026-12-29T10:03Z In the twenty-fifth image, whose full run (52484854570) is building its images; no agent is at work on it until that run is read.
- 2026-12-29T11:15Z In image 25. Its first full run was right but for one row of a test, which was older than the rule it checks; the test is corrected and runs again now.
- 2026-12-29T12:15Z AC12 was not run here: the tool for the Mac's virtual machine has no accounts test.
- 2026-12-29T12:50Z checked: Built, read by both outside harnesses, and tested on the image: each of the three, with a line of the person's, a line of another account's and one of the system's
- 2026-12-29T12:50Z Image 25 is on main. An administrator is asked at a restart or a shut-down while others are signed in, and the row that was corrected is green on the image.
- 2026-12-29T12:50Z done
- 2026-12-29T23:34Z Correction: on today's images the administrator is NOT asked yet. The service and the desktop have their halves, and the test on the image turns the switch on for itself. The images have the switch off until a change between two people also ends rightly at a sleep and at a sign-out (T1940), which is being built now.
