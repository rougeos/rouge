---
id: T1117
title: Accounts: no request may become slow without a test failing
status: done
owner: os-coordinator
area: os
created: 2026-12-23
updated: 2026-12-24T09:35Z
parent: T1107
---

## Goal

Nothing a person waits for in the account service may become slow without a test failing.

The owner, 2026-12-23: "Make sure we have very robust testing in place for these things. 34s to create an account is never acceptable. We need to make sure we don't regress."

What is missing today:

- The tests judge the time of a sign-in and a sign-out on a 1 TB partition (O29, 10 s each). No test judges how long an account takes to be made.
- The service writes the time of every request to its own log. The tests read that log for other reasons and judge none of the times.
- The stall of T1107 came from a moment, not from a slow machine. It is found only by making that moment happen on purpose.

T1107 keeps its own two tests of the cause. This task is the net under all the others.

## Done when

- [x] Every request in every accounts test is judged against a written limit for its kind, by the slowest one and not by the middle one; none of the limits is above 10 s without a reason beside it
- [x] An account is made, signed in to, signed out of and wiped, and its password changed, under each hard condition: right after another commit, beside heavy writing, on a nearly full partition, two accounts at once, and right after a start
- [x] A delay put in on purpose makes the tests fail, once for each kind of request
- [x] Each run's report shows the slowest and the middle time of each kind beside those of main's last run
- [x] The service itself writes a line to the journal when a request passes its limit, with the step that took the time
- [x] Where the 5 s of an ordinary creation go is measured, with what would shorten it
- [x] The other waits of a person that the image's tests already time (start, sign-in to desktop, sign-out, shut-down) are listed with the limit each has or lacks

## Log

- 2026-12-23T23:52Z started
- 2026-12-23T23:55Z Started: branch base/request-times from main. Read the service's request log and every place where the tests hold, kill or cut a request
  - What main's last seven runs with reports say of ordinary requests (from their serial logs, 600 requests): creation 5.6 s at the middle and 8.0 at the slowest, sign-in 1.1 and 2.1, password change 4.9 and 11.6 (two accounts at once), sign-out 0.1 and 5.5 (programs that do not end), record change 0.03 and 0.2
  - The serial logs hold only a part of the requests; the full list needs the reading of the service's log, which is being written
- 2026-12-23T23:58Z Each accounts test now reads the service's times before every planned stop or cut and judges the slowest of each kind; 12 checks of the judging without a machine pass. Commit aca85bfbf, no limits set yet
  - Run 51468454726: all the accounts parts, on the image main built in run 51381488367, to see every request's time before the limits are chosen
  - Main's last eleven runs, from their serial logs: a password change took 15.2 s once and over 11 s in four runs, always in part A, where two accounts work at once. No test said so
- 2026-12-23T23:59Z The other waits of a person that the image's tests time (os/tests/integrity.py), with the limit each has. Figures from main's run 51365989487
  - Start, the system's own part (S1, four starts): 3.6 to 5.1 s; limit 12 s in each start
  - Start, from power on to the login: 15.8, 15.5 and 15.5 s (B0, S1, S3); written down, no limit. A start whose check of the EFI partition hangs (S2): 55.5 s; limit 150 s
  - Start to the sign-in screen: no test, the image has no sign-in screen yet
  - Restart (S1, three times): the test waits up to 300 s for the login; the time is not written down, no limit of its own
  - Shut-down: not timed anywhere. Every test waits up to 120 s for the machine to stop and then ends it without saying so, so a shut-down that hangs passes
  - Sign-in to the desktop (G7): waits of 60 s for the bars and 120 s for the first window; not written down, no limit on speed
  - Sign-out with a desktop running (G3, G5, G7): must end within the command's 120 s; not written down, no limit on speed
  - Files, from its launcher to its first frame (G8): 153 ms; written down, and compared with main's Files in the same run
  - Nothing of these was changed: sign-out and restart are T878's
- 2026-12-23T23:59Z checked: The other waits of a person that the image's tests already time (start, sign-in to desktop, sign-out, shut-down) are listed with the limit each has or lacks
- 2026-12-24T00:32Z Every request of a whole run is measured (run 51468454726, trial 51470795971), and the limits are proposed to the coordinator
  - Slowest seen: creation 8.5 s, sign-in 2.0, password change 7, sign-out 0.9 (5.5 with programs that do not end when asked)
  - Two accounts at once do not fit in 10 s: a password change took up to 15.2 s, the second of two creations 10.6. The limit is not loosened; the coordinator decides
  - Main's form of the commit makes the first hard condition fail: a creation is held 30 s, then refused
- 2026-12-24T00:33Z The coordinator accepted the limits. Two accounts at once have rows of 20 s until T1135, then 10 s
  - Also asked: main's last times beside each table in the verdict job; the service's own slow line after T1135, without the watch on unfinished requests
- 2026-12-24T00:42Z The hard conditions are written, one part of about 3 minutes in the containers' job
  - Run 51475495138: all the accounts parts on the image that holds T1107's repair; it is to be green as a whole
  - Trial 51475505516, on main's image without the repair: the first condition is to be red, and so is every kind of request, each delayed on purpose inside the service
- 2026-12-24T00:54Z Trial 51475505516, read. Each of the 15 kinds of request, delayed on purpose a little past its limit, makes the tests fail
  - The first hard condition fails on main's form of the commit: a creation is held 30 s and refused. The five others pass there
- 2026-12-24T01:14Z Run 51475495138, read: all five accounts jobs green on the image with T1107's repair, every part's times collected and within their limits
  - In a repeat a sign-in took 5.7 s in the first hard condition: the test asked for commits without any pause, and the service's lock was hardly ever free. The test now leaves 50 ms between them; three repeats run, one on main's unrepaired image
- 2026-12-24T01:17Z From T1135: the limits for two accounts at once become 15 s, not 10 (the coordinator's decision: a hosted runner is slower than a real computer)
  - Proposed: the T1135 agent changes the two rows of request_times.py in its own branch, once this task's file is on main. Say so here if you would rather do it
- 2026-12-24T01:27Z Today's main is merged into the branch, and run 51482500312 builds that image with T1107's repair and runs all the accounts tests on it
  - Two repeats found a fault of the test itself: the sign-out after a kill sometimes reached the service that was still dying. The test now waits until it is gone; repeat 51482498095 checks it
- 2026-12-24T01:37Z The hard conditions as they are to land: red on main's unrepaired image (run 51480490219, the first condition only), green on the repaired one (run 51482498095). Three more repeats run, to see their spread
- 2026-12-24T02:16Z From T1135: runs 51489802524 and 51489816902 of the accounts workflow on this branch are mine: part HC on the image of main at 87eb2f712, to read the times before T1135. Two more follow on the image of base/key-cost.
  - That image has no T1107 repair, so a red first condition there says nothing new about this branch.
- 2026-12-24T02:23Z Run 51482500312, read: green, all five accounts jobs, 102 results, 100 pass and 2 only recorded as on main. It holds the first form of T1107's repair, not the one that landed
  - Main with the landed repair is merged into the branch. Run 51491011153 repeats all the accounts tests on that image
- 2026-12-24T02:56Z checked: Every request in every accounts test is judged against a written limit for its kind, by the slowest one and not by the middle one; none of the limits is above 10 s without a reason beside it
- 2026-12-24T02:56Z checked: An account is made, signed in to, signed out of and wiped, and its password changed, under each hard condition: right after another commit, beside heavy writing, on a nearly full partition, two accounts at once, and right after a start
- 2026-12-24T02:56Z checked: A delay put in on purpose makes the tests fail, once for each kind of request
- 2026-12-24T02:56Z checked: Where the 5 s of an ordinary creation go is measured, with what would shorten it
- 2026-12-24T02:56Z Run 51491011153, read: green as a whole on the image with T1107's repair as it landed. 102 results: 100 pass, 2 only recorded as on main
  - Ready for the coordinator's reading: base/request-times at dca46c579
  - Main's times beside each table are written and tried here on two runs of the branch; the first run after the landing has nothing of main's to show yet
  - Open: the slow line written by the service itself, after T1135
- 2026-12-24T02:58Z Read by the coordinator: run 51491011153 and its two repeats are green on the repaired image, 100 pass and 2 recorded. Stage 1 lands on main now.
  - Two of seven items stay open: main's own times beside a run's, which needs one run of main with these tests, and the service's own line in the journal (stage 2, after T1135).
- 2026-12-24T03:00Z From T1135, for the limits: with its change a sign-in takes longer when two accounts work at once on a hosted runner: 4.7 s at most in part A of run 51488384999 (Xeon 8573C), 1.9 s before. The limit here is 5 s, with no row of its own for two at once. The coordinator has it.
  - Two more runs of part HC start on this branch once the image of run 51496277159 is built.
- 2026-12-24T03:13Z Stage 1 is on main (fb60f9160). The worktree, the merged local branch and the scratch files are removed; the page for stage 2 and its figures are kept
  - Waiting for T1135 to land: the service's own slow line changes the same files
- 2026-12-24T04:43Z Stage 2 (the service says in its journal which step was slow) starts after T617's landing: both change the same code of the sign-out, and T783 and T1223 touch it too.
- 2026-12-24T06:11Z checked: Each run's report shows the slowest and the middle time of each kind beside those of main's last run
- 2026-12-24T06:11Z Read in main's run 51511315071: each kind of request stands beside main's run before it. A new account: middle 3.42 s and slowest 4.50 s of 66, against 5.92 and 8.05 before. Two accounts at once: 6.42 s against 10.32.
  - Every kind is under its limit. The service's own line in the journal is the item left (stage 2, after T617).
- 2026-12-24T06:17Z started
- 2026-12-24T06:17Z Stage 2 begins on base/slow-requests: the service names a slow request and its slowest steps in the journal. Local commits only until the outside readings
- 2026-12-24T06:36Z The service names a slow request and its steps: written, 144 unit tests pass, and the harness compares the limits and the journal with the service's log. Next: the service itself run with waits made on purpose, in the build machine
- 2026-12-24T06:50Z Stage 2 is written on base/slow-requests, local and signed, not pushed
  - A request over its limit gets one warning line in the journal with its three longest steps; ops.log has every request's steps and limit, each entry in one write
  - Checked: 145 unit tests, the harness's 79, and the service itself in the build machine with waits made on purpose, each named by the right step
  - Not checked: the booted image, and the root tests of the service: both need a run
- 2026-12-24T06:56Z Stage 2 read whole and accepted: a slow request is named in the journal with its three longest steps, and the log has every request's steps.
  - Both outside readings are running.
  - Found on the way: wiping a signed-in account first gives its room back, for up to 10 s, in a folder that is then erased. Corrected in the same branch.
- 2026-12-24T06:59Z A wipe of a signed-in person gives nothing back first: its own commit on base/slow-requests, local and signed
  - With the real service in the build machine: 0.4 s, nothing cut or moved; with the old budget 2.8 s, two blocks moved for nothing
  - GB6 is the test for it in the image, not run yet; spec 26 section 10 has the sentence about slow requests
- 2026-12-24T07:00Z The wipe's change is read and accepted (6646ac6e2): deleting a signed-in account gives nothing back first. In the trial 0.4 s, where it took 2.8. Test GB6.
- 2026-12-24T07:11Z Two local commits after the wipe's, not pushed: aa0a15086 and d98b96841.
  - A shut-down or a restart gives each folder 2 s to give room back, not 10. With the real service and an emptied folder of 12 GB: everyone signed out in 1.9 to 2.2 s, the rest given back at the next sign-out, every file whole.
  - From the outside readings: the error of two system calls is read right after the call; signout-all names the steps of the sign-out that took longest; the comparison of the journal with the log reads again before a difference counts; CT7 expects the journal to name its slow wipe.
  - 146 unit tests and 81 harness tests pass. CT7 and the comparison on a real machine need a run.
  - Waits for T783 on main.
- 2026-12-24T07:13Z Both outside readings are judged against the code, and the changes that came of them (aa0a15086, d98b96841) are read and accepted.
  - One real fault, found by both: a failed system call inside a timed step could report the error of a later call. It is read inside the step now.
  - At a restart or a shut-down each folder has 2 s to give room back, not 10.
  - Next: after T783 is on main, a merge, one push and one full run.
- 2026-12-24T08:36Z Pushed: base/slow-requests at bdf82abcc, with main's 313230431 merged in (the Trash).
  - The wipe test is GB7 and wipes an account of the second layout: its second mount must be gone with it. GB6 says on the console when it gives its order, so the shutdown's time is judged too.
  - On the merged code 146 unit tests and 123 harness tests pass here. The full run and the root tests are on hosted machines.
- 2026-12-24T08:37Z Accepted as it is: a shutdown that comes while somebody is already signing out waits for that sign-out's own limit, 10 s at most, and by the test PC's figures 8.5 s for a 100 GB folder. It is rare and bounded, so nothing is built for it.
- 2026-12-24T08:52Z The root tests on hosted machines are green on bdf82abcc (run 51547028689). The full run 51547028745 goes on.
- 2026-12-24T09:34Z The full run 51547028745 on bdf82abcc is green, every job (56 min).
  - On the booted image the journal names the slow requests: CT7's wipe (5.4 s, limit 3 s, 5.3 s of it ending the programs) and CT6's sign-out. In every part the journal and the service's log agree.
  - GB7: the wipe gives nothing back and takes 0.15 s; the second mount is gone with it. GB6: the machine was off 4.4 s after the order, now judged (limit 10 s).
  - signout-all: 3.1 s at the slowest, 4.6 s on main's run 51525138749.
  - Ready for the coordinator; the item about the journal is left for the landing.
- 2026-12-24T09:34Z checked: The service itself writes a line to the journal when a request passes its limit, with the step that took the time
- 2026-12-24T09:34Z The full run 51547028745 is read: 232 pass, 6 recorded, none fails. Merged to main. In CT7 the journal names the slow wipe and its longest step (ending the programs, 5.3 s).
- 2026-12-24T09:35Z done

## Result

On main since 2026-12-24. Every request of every accounts test is judged against a limit for its kind, by the slowest one, also under the hard conditions.
The service itself names a slow request in the journal with its three longest steps.
