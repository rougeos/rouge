---
id: T661
title: Launch: a second start of an installed app reaches the one that is open
status: done
owner: t656-app-package
area: kit
created: 2026-12-23
updated: 2026-12-27T23:33Z
---

## Goal

A click on the icon of an installed app that is already open does nothing today: the second start is refused.

Each start of an installed app is a sandbox of its own. The second finds the app's name taken and cannot read the process that holds it. Once it can, our own rule refuses a sandboxed owner, and the running app refuses a sandboxed caller. Read in kit/crates/core/src/launch.rs (check_owner, check_caller) on 2026-12-23, not run.

Two parts:
- the caller is known from the bus (GetConnectionCredentials gives a process handle), not from /proc, which a process cannot read across user namespaces. The Mac hardware work already does it this way;
- a rule that lets a sandboxed app take a launch from another copy of the same app. How it knows that it is the same app is the design question.

It blocks the first real installed app (T245, T656). A program of the image with a private temporary folder of its own needs only the first part.

## Done when

- [x] A short design, read by the coordinator; the second start of an installed app that is open brings it forward, in the image; a launch from another app's sandbox is still refused; both outside readers have read the change before it merges

## Log

- 2026-12-23T07:29Z From the base system's trial of an installed app (T245, T656), 2026-12-23: the app installs, starts and draws; its second start is refused.
  - Two limits, read in the code by T656's agent and not run:
  - An ordinary program of the same account, outside any sandbox, can take an app's name on the bus: dropping the check on the owner would mean trusting those.
  - The open app also refuses a sandboxed caller (check_caller, beside check_owner, in kit/crates/core/src/launch.rs): relaxing the owner's check alone would not make a second start work.
- 2026-12-23T07:52Z assigned: t656-app-package
- 2026-12-23T07:52Z Assigned. A design note first, then the coordinator's word, then code; both outside readers read the code before it merges.
- 2026-12-23T07:52Z started
- 2026-12-23T07:54Z Started on the design note, no code. Read so far: the launch rules, the bus module, the base system's notes on the proxy, T677's and T511's notes.
  - known already, seen on the image: a sandboxed app reaches the bus through Flatpak's proxy; what the bus says of the app is the proxy's process, in the app's own control group
  - not known: what a program INSIDE a sandbox can learn of a caller; a stock Flatpak is set up in a scratch folder of a local Linux machine to measure it
  - asked of the launch code's owner: what T630 and T590 change in the same functions
- 2026-12-23T08:00Z The design note is written: kit/docs/proposals/second-start.md on kit/t661-second-start. No code.
  - measured with a stock Flatpak of the image's version, in a scratch folder of a local Linux machine (removed since); not on the image
  - inside a sandbox the bus describes every caller alike: another copy, another app, an unsandboxed program
  - the proxy keeps strangers out by default, but not an app granted the name, nor one whose id is the beginning of ours
  - all copies of one app share a folder no other app sees; a copy lists its bus name there, and only listed names are taken. Tried with a stand-in: every hostile case was refused
  - a document given to the second copy opens in the running one too: the portal gives it to the app, not to one start
  - an image program with a private /tmp can still read a caller's control group, not its root: a smaller change that can land first
  - three questions are for the base system's coordinator, in the note
- 2026-12-23T08:02Z The base system's coordinator has read the note whole and agrees with the rule. Its three answers are in the note:
  - an app is never granted another app's folder, not even by a grant file
  - the image will refuse to start a Flatpak that gets no scope of its own (a patch still to be made)
  - our own ids are to have exactly three parts, so that no other id can begin one
- 2026-12-23T08:04Z The coordinator read the design note (kit/docs/proposals/second-start.md) and accepted it.
  - The private /tmp change lands first and alone, then the rule for sandboxed copies; both outside readers read each.
  - Added: a launch is sent to the owner's unique name, never to the app's name, so it cannot reach whoever takes the name in between.
- 2026-12-23T08:06Z The first change is written, on kit/t661-private-tmp: an app with a private /tmp takes launches.
  - the coordinator's idea was tried and works: such an app can still read a caller's name, and Flatpak's bus proxy is refused by it, so a sandboxed app that has no scope is not let in
  - it applies only where the app's own user map shows such a namespace, never because a read failed
  - a remote job builds it, runs the launch checks, and breaks the rule twice to see the new checks fail
  - the real case needs the image: the check container lets no process make a user namespace
- 2026-12-23T08:08Z The rule for a private /tmp never applies inside a Flatpak's sandbox, whose user map looks the same (asked by the coordinator; a unit test).
  - read on the image by the base system: the user map is the one line the rule asks for
  - the temporary-folder task does not wait for this; it lets the image make /tmp itself private afterwards
  - the prompt for the two outside readers is written; the remote job waits for a slot
- 2026-12-23T08:24Z The private /tmp change is compiled and tested on Linux (aarch64), at 0b1bf66f2.
  - Unit tests: 31 pass. The launch checks (private /tmp, handing over, serving): 26 or so pass, none fails.
  - Broken on purpose, twice: without the proxy's name rule the proxy is taken, and without the new branch the caller is not told by its name. The named checks fail each time.
  - Not judged there: a real user namespace, which that machine does not let a process make. A stand-in gives the rule the same map. The real case is the image's to show.
  - Next: both outside readers, started by the coordinator.
- 2026-12-23T08:24Z Correction to the entry above: 25 launch checks pass, 0 fail, 4 not judged.
- 2026-12-23T08:24Z Main merged into the branch (one conflict, in the changes file); the head is 2ad602ae1. Sent to the coordinator with the readers' prompt.
- 2026-12-23T08:35Z The private /tmp change is read by both outside readers.
  - No way in for a sandboxed app was found, beyond the case accepted in the design.
  - The checks have a gap: the second start ran outside the private /tmp. Fixed in one round, with a read at the start instead of at the first call.
  - The image's own test of a sandbox without a scope is asked of the OS coordinator.
- 2026-12-23T08:35Z Both outside readers answered on the private /tmp change; the coordinator ruled: one round of six small changes, mostly in the checks.
  - No way in for a sandboxed app was found beyond the case already accepted.
- 2026-12-23T08:37Z The review round on the private /tmp change is written, at 63774b215; one remote job is in line for it.
  - A second start in the checks runs where the first runs, and must tell the owner by its name; a new check has it refuse an owner named as the bus proxy.
  - The app reads its own namespace once, as it claims its name.
  - The three reasons a machine makes no user namespace are three lines; tried here against stand-ins for the program.
  - The note lists each further caller that is taken now, and what holds if the proxy is ever renamed.
- 2026-12-23T08:54Z The review round passes on Linux (aarch64), at 63774b215: 31 unit tests, and all the launch checks: 115 pass, 0 fail, 4 not judged.
  - Broken on purpose in two ways, the named checks fail each time, the new one for the owner included.
  - Not shown yet: a real user namespace, which is the image's to show.
  - Sent to the coordinator to read and land.
- 2026-12-23T08:55Z Read whole by the coordinator, 2026-12-23: the code, its checks and the note. Accepted at 63774b21.
  - It changes only an app that runs with a private /tmp; every other app judges its callers as before.
  - The name of Flatpak's proxy is what tells a sandboxed app with no group of its own. An image test with a real one has to hold that name.
  - A full run on the joint tree (kit/joint-train-1223c) has started. It lands after that.
- 2026-12-23T08:55Z The private /tmp change is accepted at 63774b215 and is in today's joint run; its branch is frozen.
  - Next: the rule for copies of a sandboxed app, a page of design first.
- 2026-12-23T08:57Z The page of design for the code is in the note, and with the coordinator and the launch code's owner.
  - In a sandbox nothing is asked of the bus about a caller: a look in the app's own folder answers.
  - The workflow's container lets no process make a sandbox, so its checks use a stand-in folder; the image's checks hold the rest.
  - Waiting for the coordinator's word before code.
- 2026-12-23T08:57Z The code's design for an installed app's second start is read whole and accepted, 2026-12-23 (kit/docs/proposals/second-start.md, "The code").
  - Three additions: the start must not get slower, with the figure; one line in the log when the app's folder cannot be used; the folder must be the person's own and closed to others.
  - The checks on the image (11 to 15 in the page) are needed before this task is done.
- 2026-12-23T08:58Z The page is accepted; the code of the rule for sandboxed copies is begun, on its own branch.
  - Added by the coordinator: the start must not get slower (a figure is wanted), a folder that cannot be used is said in one line, and the folder is opened once and must be the person's own and closed to others.
- 2026-12-23T09:04Z The code of the rule for sandboxed copies is written, at ea3bba04e; not compiled yet, a remote job is in line.
  - The launch code's owner read the page first and found two faults in it, both corrected: one rate for all copies would have refused ordinary clicks, and a second start that becomes the app must keep its file.
  - The job runs all launch checks, then breaks the rule in eleven ways and looks for the named checks to fail. It also gives the time a start's claim takes with the rule and without it.
- 2026-12-23T09:05Z Correction: the job breaks the rule in eight ways, not eleven.
- 2026-12-23T09:30Z Preview is named as the first app to ship as a package, and its later opens depend on this task.
  - Two things it needs are not checked yet: that an exported entry asks for the portal's paths, and whether such a path can be written through. Said to the coordinators, for the image's test.
- 2026-12-23T09:32Z The base system tried a file opened with an exported entry on the lab machine (T701): the portal's path is given, the open copy reads it, and it can be written through too. The note says so.
- 2026-12-23T09:49Z The rule for sandboxed copies compiles and passes on Linux (aarch64), at ea3bba04e: the core's unit tests, and all launch checks: 135 pass, 0 fail, 4 not judged.
  - Two starts at once, 20 times: one owner each time.
  - Broken on purpose in eight ways, every named check fails.
  - A start's claim takes 0.34 ms with the rule and 0.33 ms without it (no Flatpak proxy between).
  - One check did not reach the case it was made for (a second start answered Ending, which becomes the app). It has a check of its own now, and a second job is in line.
- 2026-12-23T10:28Z The rule for sandboxed copies is ready for both outside readers, on its branch at 5787d199d, main merged in.
  - The second job passed: all launch checks, 136 pass, 0 fail, 4 not judged; the rule broken in nine ways, every named check fails.
  - New: a second start that is told Ending and becomes the app stays listed, so a third start reaches it.
  - A short job runs the ninth break alone, to see that its check fails for that reason.
  - Left for the image: checks 11 to 16 of the note.
- 2026-12-23T10:36Z Both outside readers have read the rule for sandboxed copies: it holds. No other app can have a launch accepted, and a second start sends its files to a copy only.
  - What changes before it lands is its behavior on a bad day: a copy's file is held by a lock and no longer judged by its age, so that a sleep of the machine or a jump of the clock never unlists a running app.
  - A caller that is not a copy can no longer use up the allowance of ordinary clicks.
- 2026-12-23T10:36Z Both outside readers have answered: the rule holds. Changes to make, as the coordinator ruled.
  - A copy's file is held by a lock for its life, and the age of a file goes.
  - GetId gets a time limit; the end of the name is confirmed before the file goes.
  - More checks: the rate of one copy and of all, a listed caller of another app, one owner left listed.
  - Three more things for the image's list.
- 2026-12-23T10:57Z The readers' findings are in, on the branch at d95cdf43b.
  - A copy holds a lock on its own file for its life, so files left by a crash go at once and a living copy's never does.
  - The core's unit tests pass on Linux arm64; seven breaks of the new rules each fail a test; the backend type-checks.
  - Not run yet: the behaviour checks, which are sharper now. The coordinator starts that run.
  - Three more checks for the image: 17 to 19 of the note.
- 2026-12-23T12:37Z On main at 2310ebc42. What is left is the image: a second start of an installed app that is open, tried on an image that holds this commit.
- 2026-12-23T12:37Z blocked: the next desktop pin in the image: then the second start is tried on the test PC
- 2026-12-23T16:18Z The desktop pin that holds this change is on main (46d500b7d). The trial on the image is asked of the OS coordinator.
- 2026-12-23T20:41Z One line of the check failed once on x86_64, in tree D's run 51420238207: `launches.copies.ran`, a trace line of the app's log that is not whole JSON. t486-app-lifetime has it, from the coordinator.
  - Read: the case `left-files` parses every trace line and stops at the first broken one, and the rest of `copies` did not run. Suspected: `eprintln!` writes a line in several pieces, and another writer of the same log came between two.
  - A hosted x86_64 job starts the app many times under load, prints each broken line as it is, and shows how one line is written.
- 2026-12-23T20:41Z A second red line on x86_64, in run 51421014369: `launches.copies.living-file`. By its own figures the app did right: the file of the owner that was killed is gone, the living copy's is still there.
  - What was missing is the trace line that says so. The check's reader skips a line that is not whole JSON, waits 10 s for it, and is red. So both failures would have one cause, a broken line in the app's log; not shown yet, the job gh-51433356677 is to show it.
- 2026-12-23T21:01Z The cause of both red lines is shown (hosted x86_64 job gh-51433356677, unchanged code): in 5 of 2,826 starts one trace line of the app's log is broken.
  - Each time the app's JavaScript thread wrote its own first-frame line, whole, into the middle of a native line. The standard `eprintln!` hands a line over in up to nine writes.
  - The broken line is 134 characters long, where tree D's error stands. Both cases waited 10 s for it.
  - Repaired at the writer, on kit/t661-whole-lines: the core, the backend and the Node module put a line together and write it once. The launch checks tell at their end of any line that is not whole.
  - A hosted x86_64 job proves it: the launch checks three times, the same starts under load, and the writes of one start.
- 2026-12-23T21:35Z The repair of the two red launch lines on x86_64 is proved: 1653443e9 on kit/t661-whole-lines, hosted job gh-51437167069 (x86_64).
  - A line of the framework goes to the log in one write now, so another thread cannot land inside it. strace shows one write a line, where it was up to nine.
  - 2,723 starts read whole, 1,593 of them with six busy loops beside them: 0 broken lines in 19,061. Before the repair: 5 broken in 2,826 starts.
  - The whole launches part three times: 194 PASS, 0 FAIL, 4 UNJUDGED (as on x86_64 without the compositor). It has a new line, launches.whole-lines, that names a broken line if one comes back.
  - Not run: arm64, macOS, the other behaviour parts.
- 2026-12-23T21:51Z A second fault in the same check, not the torn line: launches.py was stopped by its 240 s limit on arm64 (run 51440004766, behaviour-2), 137 s after launches.copies.the-rate-of-all.
  - The step it was in stops the open app and runs a second start. Every wait there has an end by reading, so the cause is not known.
  - gh-51446585235 repeats that step on arm64 and records the processes if it hangs.
- 2026-12-23T22:22Z The step that was silent for 137 s does not hang by itself: 111 rounds on arm64 (gh-51446585235), each second start ended after 12 s as it should.
  - The cause is still not known. The check now says, 15 s before its limit, where each of its threads is and what every process waits for (c72725f38, the check only).
  - Two arm64 jobs run the whole part again and again, about 25 to 30 rounds together: gh-51452232200 and gh-51452250395.
- 2026-12-23T22:44Z A log line written at once is on main in 320739718. Left: a second start on an image, and the cause of the one check that stood still.
- 2026-12-23T23:01Z The part ran 24 times in its real order on arm64 (gh-51452232200, gh-51452250395): the silence of 137 s did not come back. Its cause stays unknown, seen once in run 51440004766.
  - What a stuck run says works: it names the line the script waits in, and lists the processes.
  - Found on the way, a fault of the check and not of the app: from the eighth round on, launches.serving.root-stalls and stuck-cap were red every time.
  - The check keeps the last 240 characters of an answer. Once the bus has given out 10,000 connections, their longer names push the start of the error name out.
  - A normal run makes about 1,400 connections, so the workflow has not met it.
  - Both changes are on kit/t661-stuck-says-where (b7f8f5c06, from main, the check only). gh-51459159072 proves the second on a bus past 10,000.
- 2026-12-23T23:02Z The whole launches part ran 24 times on arm64 (gh-51452232200, gh-51452250395): the silence of 137 s did not come back.
  - Rounds 8 to 12 fail two checks on both machines, by the check's own fault: past 10,000 names on the bus the answer is longer, and the check looks for the error's name in its last 240 characters only. It is corrected on the branch before it goes into the sixth tree.
- 2026-12-23T23:02Z The launch checks judge a caller's whole answer and cut only what they print (4475201b5, kit/t661-whole-lines)
  - The cut one lacked the error's name once the bus had given out some 10,000 names.
  - Seen with a stand-in for the bus that gives such a long answer: the old check does not find the name, the new one does. The part itself was not started.
- 2026-12-23T23:07Z The cut answer: proved on arm64 with a bus past 10,000 connections (gh-51459159072), 2 FAIL as it was and 0 with more room. The coordinator has given the final form of it to t656-app-package (judge the whole answer, cut only what is printed), so b7f8f5c06 is there to use or to leave.
  - The fifth tree on x86_64 (run 51450202634): launches green, 775 trace lines, none broken.
- 2026-12-23T23:22Z The launch checks' whole answer (4475201b5) is seen on a real bus that has given out more than 10,000 names (run 51461222700, arm64)
  - The whole answer judged: 18 PASS, 0 FAIL. The old 240 characters, on the same bus: 16 PASS, 2 FAIL (root-stalls and stuck-cap).
  - The whole part on a new bus: 194 PASS, 0 FAIL. Main has three checks more, which came after this branch began.
  - Two runs before it checked nothing, by faults of the job's script, and count for nothing (51460255901 and 51460473134).
- 2026-12-24T02:26Z The launch checks judge a whole answer and say where they stand, on main in b80e832b8. Left: a second start on an image.
- 2026-12-24T22:36Z The silence of 137 s after launches.copies.the-rate-of-all came back, for the second time: main's run 51675901905 at a5749c683, behaviour-5 on arm64. This time the check said where it stood.
  - It is the check's own process, not the app. The second start had ended (it is there as a zombie), and the open app was stopped, as the step wants it.
  - Python was still in the start of that program: it waits there until nobody holds the writing end of a small pipe, and somebody did. Who, the list of processes does not say.
  - Next: when its time is up the check also names who holds the other end of each pipe it waits on. It goes into the next joint tree.
- 2026-12-24T23:09Z On main in 4380ce657: a launches check that stands still names who holds the other end of each pipe it waits on, before its list of processes. The cause of the two standstills is still not known.
- 2026-12-27T21:45Z blocked: A second start on the image: it becomes a line in the image's delivery test (T2213).
- 2026-12-27T23:33Z checked: A short design, read by the coordinator; the second start of an installed app that is open brings it forward, in the image; a launch from another app's sandbox is still refused; both outside readers have read the change before it merges
- 2026-12-27T23:33Z done

## Result

A second start of an installed app that is open brings its one window forward: seen on the image, where the second start ends with 0 and there is still one window.

A launch from another app's sandbox is refused by the app itself, as not a copy of it, also where the bus lets the call through.

Both outside readers read the change before it merged. Both looks are lines of the base's image tests from now on (DL1 and DL4, with its sixteenth), each seen red with its fault.
