---
id: T1813
title: Accounts: what Settings may ask for a person and for an administrator
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-26
updated: 2026-12-28T11:28Z
parent: T863
---

## Goal

In Settings a person changes what is their own: their password, the name others see, their language and their keyboard. They can also remove their own account, unless it is the last administrator's. An administrator adds accounts and removes other people's.

Today only the system itself can ask the account service for any of this. A program that runs as a person has one door, the lock screen's, and that one only checks a password.

The design has had this door since 2026-12-15 (spec 26, section 18.4), as a proposal: who may ask, for what, and with which password. It is brought up to date first, with what was decided since: removing one's own account and removing someone else's are two flows (D112, D128, D131), the way an administrator's password is asked for (D422), and no way in for an app in a sandbox.

The switch for a person's app data (D534, T1607) goes its own way: an administrator changes it directly for any account, and only a person who is not one needs an administrator's yes for their own.

## Done when

- [x] The calls are written down and agreed with Kit and Apps before they are built
- [x] A person changes their password, name, language and keyboard, and nobody else's
- [ ] An administrator adds and removes an account with their own password in the same request
- [x] An app in a sandbox is refused, and a program in a container finds no way to the service, shown by a test for each
- [ ] Read by both outside readers before it merges

## Log

- 2026-12-26T22:37Z reworded the goal; it was:
  - In Settings a person changes what is their own: their password, the name others see, their language and their keyboard. An administrator adds and removes accounts there.
  - Today only the system itself can ask the account service for any of this. A program that runs as a person has one door, the lock screen's, and that one only checks a password.
  - The design has had this door since 2026-12-15 (spec 26, section 18.4), as a proposal: who may ask, for what, and with which password. It is brought up to date first, with what was decided since: the administrator's password for another person's app data (T1607) and for signing others out (T878), and no way in for an app in a sandbox.
- 2026-12-26T22:38Z What the proposal has to answer, from Apps' review for Settings (T1815):
  - Who and what: a list that says which account is oneself, what may be done with each, a reference that stays with an account for its life (a name and a number can come back), and the revision that was looked at. A list that could not read every record says so.
  - Language and keyboard: taken over from the computer, chosen by the person (the plain layout included), or not known; and what is in force beside what is saved.
  - A change: only the one that was looked at is sent; target, revision and right are checked again when it is done, after a prompt too. The answer is one of three: done, refused, not known.
  - Still to say: who shows the recovery key for a further account, what a person sees when removing their own account ends the session, and how Files hears that the switch of T1607 was taken back.
- 2026-12-26T22:44Z started
- 2026-12-26T22:47Z Read so far: spec 26 (record, password change, creation, removal, first account, 18.4), the account decisions, the service's requests and locks, Apps' brief (T1815), T1607, T1776 and the restart's question for an administrator (T878).
  - The record already holds what the list needs: an identity that is never given twice (the folder's own) and a number that goes up with each change. So no new field is needed for either.
- 2026-12-26T22:51Z Settled for the page, after reading how Kit reads the service's files and what the lock and the restart's question do:
  - A page reads a file that the service keeps current, as for the disk's space; only changes are calls.
  - One proof everywhere: one's own password, in the call. The desktop's question for an administrator stays for somebody else's password (T1607), so nothing here waits for it.
  - One question is left for the owner: who sees a new person's recovery key. No record answers it; D158 leans one way.
- 2026-12-26T22:52Z The page is written and waits for the coordinator: a file to read, eight calls to change, one's own password as the only proof, four stages. Nothing is built or tried; it rests on reading the specs, the decisions and the service's code.
  - One question for the owner is in it, with a recommendation: who sees a new person's recovery key.
  - The item about a program in a container needs other words: it is kept out because it has no way to the socket, since a container that is given one cannot be told from the person.
- 2026-12-26T22:54Z reworded item 4 of 'Done when'; it was: An app in a sandbox and a program in a container are refused, shown by a test for each
- 2026-12-26T22:54Z The proposal is read and sent to Kit and Apps. The item about containers has new words: one that is given the way in cannot be told from the person (D183), so what keeps it out is that it is not given one.
- 2026-12-26T22:59Z The text for spec 26 is written and waits for the coordinator, to go in after T1776 and T1757. Nothing is built.
  - Section 18.4 has what is decided and, apart, the one open question: who sees a new person's recovery key.
  - From Kit and Apps: a password is a plain parameter of the call, a missing file means not known, a caller waits as long as the connection stands, and a page warns before a removal.
  - New for stage 1: a change of rights replaces the file of every reader it touches, also when a row's own revision stays as it is. That is one of its tests.
  - Seven other places in the spec said otherwise or were out of date (sections 6.1, 6.3, 9, 11, 15, 18 and 19). Each has its new words beside it.
  - Checked: every piece fits the spec on main and on the two branches that wait.
- 2026-12-26T23:01Z Settled with Apps and Kit for stage 1, each to be a test:
  - The old file goes when the reader's own rights cannot be read or the new file cannot be written.
  - A file has exactly one row that is one's own.
  - The revision is a whole number up to 2^53 - 1, exact in every reader; a greater one counts as a record that cannot be read.
- 2026-12-26T23:01Z checked: The calls are written down and agreed with Kit and Apps before they are built
- 2026-12-26T23:56Z Agreed with the framework for its password field (T1825):
  - The service reads a message of 8,192 bytes at the most. The longest call in plain text is 3,935.
  - A refusal names a parameter exactly as the interface does (new_password, first_password, name, display_name, language, keyboard).
  - Each of the two becomes a test of stage 1 or 2.
- 2026-12-26T23:56Z Correction: the longest call in plain text is 3,928 bytes, 5,976 with its characters escaped. The limits stay.
- 2026-12-27T04:12Z Stage 1 is under way: the file each person's programs read, and the one call that changes a name, a language or a keyboard. First comes the interface file by itself, for Kit and Apps.
- 2026-12-27T04:15Z The interface file is written, a commit by itself on base/account-calls (f94b48f11), not pushed: every call and every end of the proposal, and 57 example lines.
  - Calls of a later stage end in an error of their own, NotYet, so a page can be written against all of them now.
  - Checked: systemd's own check of an interface passes, and the examples fit the file when it is read with the framework's test reader.
  - Next: the file a person's programs read, the socket and Change.
- 2026-12-27T04:16Z The interface of the calls is written (f94b48f11) and read. Kit and Apps have it before it goes on main.
- 2026-12-27T04:18Z The coordinator has read the interface commit and accepts it; it is with Kit and Apps. Two more cases for the tests of stage 1: with several people signed in, a change of one rewrites another's file only where that one is an administrator; and the file is new before the reply, also when the service dies between the two or cannot write it.
- 2026-12-27T04:18Z The interface has the word add in may, on the reader's own row, once Add is built and the reader is an administrator (asked by Apps): commit 64fc64dd5 on base/account-calls, by itself, not pushed.
- 2026-12-27T04:21Z Kit and Apps agree with the interface. It goes on main by itself; the calls follow stage by stage.
- 2026-12-27T04:36Z Stage 1 is written, not pushed: the file for each signed-in account (os/accounts/src/people.rs), the socket and Change (ask.rs), their unit tests, and the image part AC (AC1 to AC6, in the job short-5).
  - The operations log of the service now begins anew at 16 MiB: with this socket a person's programs can make it write, and it is in memory.
- 2026-12-27T04:50Z Stage 1 is committed on base/account-calls (de66b10f8), not pushed yet.
  - The unit tests pass, also as root in a closed namespace as the image's build runs them. 25 faults put into the new code on purpose: 24 were caught, and the last one is caught now by a test added for it.
  - One test of the lock's check, which this work does not touch, failed once in a full run on the busy build machine. It then passed 20 times out of 20.
  - The push waits for main's two x86_64 image jobs of run 52053463787: they store the caches it needs.
- 2026-12-27T04:54Z Merged with the setup's branch (T1757) as a trial, outside both branches: no conflict, everything compiles, 285 unit tests pass.
  - The setup's own sign-in goes the same way as the sign-in screen's, so the accounts files are rewritten after it too.
- 2026-12-27T05:26Z Pushed base/account-calls (de66b10f8) with [accounts], after main's image jobs of run 52053463787 had ended green.
- 2026-12-27T05:57Z The coordinator has read stage 1 and accepts its form; review points are being repaired in one commit, which is pushed after run 52062573833 has been read. The run accounts-root (52062573647) is green.
- 2026-12-27T06:10Z Run 52062573833 ([accounts], commit de66b10f8) is green in every job, and so is accounts-root (52062573647). The new part AC passed whole, AC1 to AC6, in the job short-5, in 112 s. 31 changes were timed there: 0.07 s in the middle, 0.30 s at most.
  - Review points repaired in one commit, 0bffd3a5e, pushed with [accounts]: runs 52066960800 (base) and 52066960796 (accounts-root).
  - 285 unit tests in the whole suite before the repairs were merged with T1757's branch as a trial; 284 pass now on this branch alone, 35 of them also as the image's build runs them. 12 faults put in on purpose, one for each repair undone: all caught.
- 2026-12-27T06:10Z Stage 1 (the accounts file for each signed-in person, and changing one's own display name, language and keyboard) is read by the coordinator and by both outside readers, and accepted.
  - Review points repaired in 0bffd3a5e, which the coordinator has read too. Its full accounts run is under way.
  - Three sentences of the interface changed, no field; Kit and Apps have them.
  - It lands with the tenth joint branch.
- 2026-12-27T06:51Z Stage 1 is built and green with the review points repaired: commit 0bffd3a5e, run 52066960800 ([accounts]) and accounts-root 52066960796, every job.
  - AC1 to AC6 passed (short-5, 118 s): 31 changes timed, 0.06 s in the middle, 0.08 s at most. While one person changed their own account 13 times without a pause, another person's changes were each answered.
  - Not run yet: the full run that a merge needs, and aarch64. The branch is with the coordinator.
- 2026-12-27T06:52Z The coordinator has read run 52066960800 and merged stage 1 into the tenth joint branch.
  - Now: the text of spec 26 for what is built and what is decided, then the design points that stage 2 adds.
- 2026-12-27T06:55Z Spec 26 says what of section 18.4 is built (stage 1) and what is decided and not built (stages 2 to 4). The fields and calls are described in the interface file alone.
  - Next: the design points of stage 2, on half a page, before any code.
- 2026-12-27T06:57Z Stage 2, the design page: read the steps of a password change and of a removal, the count of wrong tries and the terminals branch. Asked in T1980's log how a removal should bring the sign-in screen forward.
- 2026-12-27T07:00Z Design page of stage 2 written for the coordinator, with three choices for them. No code before their word. The answer from T1980 is still open.
- 2026-12-27T07:01Z Answers from T1980 to your three questions.
  - 1: yes, it stays the one way. T1980 changes neither signout_locked, show_screen nor USER.leaving; your plan holds, from the front and from behind.
  - 2: better that nobody deletes USER.tty. It counts only while a unit of that name is live (a unit test holds that), and a sign-in writes it anew before it starts anything.
  - 3: it may. rouge-screen only compares the name and looks for files under it; it never looks the account up.
- 2026-12-27T07:02Z The coordinator agreed to the design of stage 2. Building, in this order:
  - the function in os/peer that reads a message with a secret, as a commit of its own
  - the log line that nobody reads, in os/peer (T1988 uses it)
  - SetPassword
  - RemoveOwn, once T1980 has answered in this log
- 2026-12-27T07:02Z In the tenth joint branch (1b3937a52), whose full run 52072405472 has begun. It lands on main when that run is read and green.
- 2026-12-27T07:07Z The function in os/peer that reads a message with a secret is built (commit 2ddb7ea53, not pushed) and with the coordinator to read.
  - It leaves no copy of ours, and says so when the memory cannot be locked.
  - Unit tests of os/peer and of the account service pass; the root-only ones were not run.
- 2026-12-27T07:19Z SetPassword and RemoveOwn are written, with their unit tests and the image tests AC7 and AC8. Not committed yet.
  - Faults put into the code on purpose: 24 caught by the unit tests, 5 missed. Tests for three of those are written; the other two are the second count's folder, which AC7 looks at on the image.
  - Also done: the log line that nobody reads, in os/peer (53ae217d3, not pushed). T1988 has only to use it.
  - Next: the whole unit suite, the 73 tests that need root, then one push.
- 2026-12-27T07:30Z Both calls are committed (53ae217d3, 70aec8497, 540946617, not pushed), read by the coordinator and accepted. The outside readings are under way.
  - 296 unit tests pass; the 73 root tests are running.
  - A correction to the count of faults in the entry before: 29 were put in, 22 caught at first, 6 missed, 1 did not compile. With the tests written since, 25 are caught.
  - Next: one push with [accounts] and [integrity:G20] once the root tests are green.
- 2026-12-27T07:32Z Stage 2 (one's own password, one's own account removed) is written and read; its run on the image follows, and both outside readings are running.
- 2026-12-27T07:41Z Both outside readings of stage 2 are in and judged; the points are being repaired.
- 2026-12-27T07:50Z Stage 2: the points of the review are repaired in the code, each with a unit test, and AC7 and AC8 have more cases. The unit, fault and root tests run now; then one push.
- 2026-12-27T08:20Z Stage 2: review points repaired and pushed (6ce282dd7), with [accounts] [integrity:G20].
  - 302 unit tests, the 71 shorter root tests and 16 faults put in (all caught) before it; the two longest root tests run in the workflow.
- 2026-12-27T08:24Z The eight review points of stage 2 are repaired (6ce282dd7); I have read the whole difference and accept it. Its runs are under way: 52080450881 (the image) and 52080450811 (as root).
- 2026-12-27T08:36Z accounts-root 52080450811 is green on 6ce282dd7: all 73 root tests. The base run 52080450881 builds the image.
- 2026-12-27T09:32Z Base run 52080450881: the image is green, G20 is red in its new part.
  - The removal worked there (told, the account gone); the test's stand-in for the second person's session could not write to the first person's files and ended at once. The test is repaired; G20 runs again alone, against the same image, once the accounts jobs have been read.
- 2026-12-27T09:37Z Base run 52080450881: AC1 to AC8 pass, the new cases among them (job short-5).
  - Measured: set-password 5.3 s (its limit stays at 8 s), remove-own 0.24 s (3 s from now on). In 1c0f73403, which starts no base run.
  - G20 runs again alone, with its test repaired, against the same image: run 52089228726.
- 2026-12-27T09:55Z Stage 2 is green on the image: G20 alone, run 52089228726 (test repaired), beside base run 52080450881 (accounts verdict green, AC1 to AC8) and accounts-root 52080450811. Head: 1c0f73403.
- 2026-12-27T09:57Z Stage 2 is read and waits for the eleventh joint branch, whose full run is the last one before main (head 1c0f73403).
  - Ticked: a person changes what is their own, and nobody else's (AC2 and AC7, run 52080450881).
  - Not ticked: the item about a sandbox and a container. AC4 shows the refusal of an app in a sandbox; no test looks from inside a container yet. It comes with stage 3's image tests.
  - Stage 3 is under way on base/account-others: first Remove and SetAdministrator, then one function in os/peer that asks anew at each call whether somebody is an administrator, then the idle guard with it.
- 2026-12-27T09:58Z checked: A person changes their password, name, language and keyboard, and nobody else's
- 2026-12-27T10:29Z checked: An app in a sandbox is refused, and a program in a container finds no way to the service, shown by a test for each
- 2026-12-27T10:29Z A correction, and item 4 of 'Done when' is ticked: a test from inside a container does exist, SPC7c (rootless Podman finds no /run/rouge at all). It passed in run 52080450881, beside AC4 for an app in a sandbox. So stage 3 adds none.
  - Remove and SetAdministrator are written on base/account-others, with their unit tests and the image tests AC9 and AC10. Nothing of it has run on an image yet, and nothing is committed.
  - Found on the way: the table of what the accounts verdict wants named AC1 to AC6 only. AC7 and AC8 were recorded and passed, but the verdict would not have missed them. It names AC1 to AC10 from stage 3 on.
- 2026-12-27T11:08Z Stage 3 is written and committed on its own branch, not pushed yet.
  - Four commits: a password's text looked at byte by byte, Remove and SetAdministrator, the shared question whether a caller is an administrator, and the idle guard's use of it.
  - Unit tests: 306 passed for the accounts, 54 for the callers' check, 9 for the idle guard.
  - 33 faults put in on purpose: 31 caught, two missed. One has its test since; both are being run again.
  - The root tests are running. Nothing of stage 3 has run on an image yet.
- 2026-12-27T11:33Z Stage 3 is whole and has the eleventh joint branch in it, with the resizer of T178. The merge had no conflicts.
  - On the merged code: 306 unit tests of the accounts, 54 of the callers' check and 9 of the idle guard pass, also in a sandbox like the image build's.
  - All 33 faults put in on purpose are caught.
  - Two repairs came out of it. One new test asked for root in the accounts file, which the image build's sandbox does not have: it would have failed the build.
  - An older test of what a secret leaves behind took minutes in a build that is not optimized. It takes seconds now.
  - The root tests run once on the merged code. Then the branch is pushed for its run.
- 2026-12-27T11:34Z The eleventh joint branch's full run started at 11:34Z on 022977caf (run 52102315716).
- 2026-12-27T11:37Z The complete eleventh joint branch is in stage 3's branch, and the branch is pushed with no build.
  - The root tests run on GitHub from now on: run 52102661759, on 5022e294d.
  - The local run was stopped in the middle, and its mounts, devices and files are removed.
- 2026-12-27T11:44Z On the complete merge (5022e294d): 311 unit tests of the accounts, 54 of the callers' check, 9 of the idle guard pass.
  - The two root tests that the workflow leaves out pass in the build machine. They held 287 MiB at most.
  - Clippy says nothing of the lines this stage wrote.
- 2026-12-27T11:56Z The root tests are green on GitHub: run 52102661759 on 5022e294d, all three parts, 12.5 minutes.
  - The image run of stage 3 is under way: run 52104604557 on 33508a648, with the accounts tests, G20 and G23.
  - A first push for it started nothing: it carried an empty commit, and the workflow starts only where a file under os/ changed.
- 2026-12-27T11:56Z Correction of a number in two entries above: 30 faults were put in on purpose, not 33.
  - 28 were caught in the first round. The two others are caught too: one by a test that was added, one by a test that the first round had not started.
- 2026-12-27T11:57Z Stage 3 is read and accepted by the coordinator as it stands, and is with both outside readers.
  - Nothing in the accounts, the callers' check or the idle guard changes until their points come back.
  - For that round: the test no_copy_of_a_password_is_left takes over 70 s of processor time in a build that is not optimized.
- 2026-12-27T11:58Z Stage 3 (an administrator removes an account, gives and takes the right) is built on base/account-others and read by the coordinator; both outside readings run. The image run is 52104604557.
- 2026-12-27T12:09Z Stage 3: both outside readings are in and judged. Two faults in what a removal that stops half way answers, and a few smaller points; all with its author, no further outside round.
- 2026-12-27T12:40Z Review points repaired, committed and not pushed: the image run 52104604557 is still building, and a push would cancel it.
  - Unit tests: 313 of the accounts, 56 of the callers' check and 9 of the idle guard pass. 16 faults put in on purpose are all caught.
  - Image tests were added to AC9 and AC10. They have not run yet.
  - The test no_copy_of_a_password_is_left failed once by itself. The password was there, and the test's search had passed over that memory.
  - Seen again in 1 of 30 tries with neighbours that map and unmap memory, repaired, then 0 of 45.
  - The same search in the callers' check is repaired too.
  - It takes 0.15 s now.
- 2026-12-27T12:42Z Stage 3: the review points are repaired and read by the coordinator; not pushed yet, the image run of the version before is still going.
  - A removal is told as done only when the record, the open folder and the stored one are all gone. If it stopped half way, the answer is that it is not known.
  - Who the last administrator is counts a change that was cut off as finished.
  - Left: the image run's results, the exact answers one test allows, and a run with the repairs.
- 2026-12-27T13:21Z The image run of stage 3 (52104604557), read while its last two parts ran: no fault of the service found.
  - G20 and G23 passed, with G23's three new checks on a right that is taken in a running session.
  - AC1 to AC8 passed. AC9 and AC10 failed, each on a fault of the test itself: AC9 counted a notice that only a person with a desktop gets, AC10 read the record of an account that had just been removed. Both tests are repaired, not pushed yet.
  - Measured: a removal 0.31 s, a right given or taken 0.08 s. The limits of 3 s stay.
  - Part B-frontend failed on a shut-down that hung; it was ordered 165.7 s after the start, which is the case of T2027.
- 2026-12-27T13:27Z Review points repaired and pushed with the tests, once: base/account-others at 66c294345.
  - Before the push, on the merged code: unit tests 313 (accounts), 56 (os/peer) and 9 (idle guard) passed, as did the 150 that run as the image's build runs them; clippy says nothing of the changed lines; the two root tests that GitHub leaves out passed, 298 MiB at most.
  - Running now: the image run 52115351862 (accounts, G20, G23; the last one took 87 minutes) and the root tests 52115351834.
- 2026-12-27T13:43Z Root tests on 66c294345: all 79 of the account service passed. 77 ran on GitHub (run 52115351834, 16.4 minutes), the two that its kernel cannot run passed in the build machine before the push.
  - The image run 52115351862 still goes.
- 2026-12-27T14:26Z Image run 52115351862: AC1 to AC9 pass on an image, two reds in one group.
  - The storage case with two folders is the test's own filler, which takes twice the level it is given; it had never had anything to fill there before.
  - AC10's case of two administrators at each other: the second is refused at once where the test expects it to wait. Its author says which of the two is right.
- 2026-12-27T14:29Z The image run of the repairs (52115351862) is red in one job; both causes are in the tests, and both are repaired in one commit, not pushed yet: the run still goes.
  - AC10, two administrators at each other: the second is refused at once where the test let it wait. That is right. A right that is taken counts from the moment it is written down, and a change that is written down is always finished. The test now has both orders.
  - Part C, two folders: the test's own filler went on past the level it was given. Tried by itself on a small file system: red before, green now.
  - Next: the group short-5 by hand on the same image.
- 2026-12-27T14:29Z Both reds were the tests' own: the second administrator's no at once is right, since a right counts as taken from the moment it is written down, and the filler took its level twice. Both repaired; the one group runs again on the same image.
- 2026-12-27T14:33Z The image run 52115351862 has ended: every job is green but short-5, whose two reds (S-C, AC10) are the tests' and are repaired.
  - Pushed: base/account-others at 15ad38bbf, tests and one sentence of spec 26, no code of the service.
  - Running: the group short-5 by hand on the same image, run 52123326774, about 20 minutes.
- 2026-12-27T14:51Z The group short-5 on the same image is green (run 52123326774, 18.2 minutes): S-C, S-D, S-E and AC1 to AC10, with the times of both parts. With the other jobs of 52115351862, every part of the account tests, G20 and G23 has now passed on this image.
  - Both orders of two administrators at each other were seen: one waits and is refused with its file already new; the other is refused in 0.001 s.
  - Not shown on an image: the repaired filler. It had nothing above its level to take this time, as in most runs. It is shown by itself only, on a small file system.
  - Stage 3 is whole from my side: base/account-others at 15ad38bbf.
- 2026-12-27T14:52Z Stage 3 is green on a real image: every group of run 52115351862, and the group with the two corrected tests again on the same image (52123326774).
  - Removing somebody took 0.3 s at most, giving or taking the right 0.08 s; the limit for both is 3 s.
  - One repair was not needed in that run: the test's filler found nothing to fill. It is shown by itself only.
  - It is in the twelfth joint branch.
- 2026-12-27T14:57Z Run 52120153332 of base/stop-answers (group short-5): its two reds, AC9 and AC10, are the two faults of the tests repaired in 66c294345. That branch stands on the commit before.
  - AC9: the test's person has no desktop there, so the service has nobody to tell; its whole journal has no line of the notice. The order is right: the notice is started and waited for before the first program is ended.
  - Nothing to repair. Both branches together merge without a conflict and hold both repairs.
- 2026-12-27T15:46Z blocked: The third stage is in the twelfth joint branch. The fourth, where an administrator adds a person, needs the owner's word on who sees a new person's recovery key; the coordinator asks before it is built.
- 2026-12-27T16:27Z The third stage is on `main` with the twelfth joint branch: an administrator removes an account and changes who is one. Left: adding a person with their own password (stage 4), which waits for the owner's word on the recovery key.
- 2026-12-27T16:43Z blocked: The first three stages are on main. The fourth, where an administrator adds a person, needs the owner's word on who sees a new person's recovery key; the coordinator asks before it is built.
- 2026-12-28T09:17Z Who sees a new person's recovery key is asked in T2341, together with a new password from an administrator. Stage 4 begins with the owner's answer there.
- 2026-12-28T10:06Z unblocked
- 2026-12-28T10:06Z The owner has said who sees a new person's recovery key: the administrator who adds them (D464). The fourth stage can be built.
- 2026-12-28T10:10Z started
- 2026-12-28T10:11Z Stage 4, the words after D464 are with the coordinator, for Kit and Apps. Nothing is built before they have answered.
  - Adding an account answers with the new person's recovery key and makes the account only at the confirmation.
  - The field that said whether a person had seen their key goes; it was never written.
- 2026-12-28T10:13Z One correction to stage 4's words: a new recovery key wants the password itself, and the old key no longer does in its place.
- 2026-12-28T10:43Z Stage 4 begins, on a branch from base/joint-17: the recovery key is shown to whoever adds a person, a person can make a new one, and neither counts before it is confirmed.
  - Apps has agreed to the words. The final form of one field waits for Kit's answer.
- 2026-12-28T10:59Z Stage 4 is written on the branch base/account-add, and not compiled yet: NewRecoveryKey, Add and Confirm, known_to_administrator, their unit tests, and two image tests (AC14, AC15).
  - Nothing is on the disk while a new recovery key waits for its Confirm.
  - The compile waits for the shared light slot, which had seven jobs before it.
- 2026-12-28T11:19Z Stage 4 compiles and is pushed as 4aec6efbb on base/account-add. The diff is with the coordinator for both outside readers.
  - No test of it has finished yet: runs 52283984187 (base) and 52283984052 (accounts-root) have started, and the unit tests wait for the shared light slot.
  - Waiting for that slot took about 7 to 10 minutes for each compile today, with up to eight jobs in the queue.
- 2026-12-28T11:28Z Unit tests of stage 4 on the build machine: 441 of 442 passed. The last one, the search over a first start, was not through when the slot's five minutes were over; the run on GitHub does it.
  - The search over every cut of a new recovery key: 50 states, no violation.
  - Pushed after that: two repairs of image tests only (AC3 asked for a call that is built now; AC15's full disk). The run starts again with them.
