---
id: T1607
title: Accounts: a switch on the account page that lets a person change their own app data
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-26
updated: 2026-12-31T04:34Z
blocked: Left: the password question tried on an image with a second account.
parent: T1115
---

## Goal

Each account has one switch, on its account page in Settings, that lets that person change their own app data in Files (Show App Data, D525). An administrator changes it for any account. Someone who is not an administrator needs an administrator's password to switch it on for themselves.

The owner, 2026-12-26: "We need a way for admins to enable it for other users, otherwise a user could get stuck."

The owner, 2026-12-26, a little later: "In terms of UI, what about: each user can do it for themselves, but a non admin user needs an admin user password confirmation to enable?"

The owner, 2026-12-26, right after: "And admins can also change it from the account page for other users, since that's where they'll also change it for themselves."

What the base brings:

- A mark for each account, kept outside the person's folder. It is off for a new account. Files and Settings read it.
- An administrator's request is done at once, for their own account or another one, on or off.
- Anyone else can ask for their own account alone. To switch it on, the system asks for an administrator's password first. Switching it off needs nobody.
- The question is the one designed for a restart with someone else signed in (D422, T878, second stage). An administrator's own switch does not need it and can come before.

The same kind of mark is planned for dev mode (T826, D420), so both are designed together.

The mark lets Files offer changes. It gives nobody a view of another person's files.

## Done when

- [x] The interface is written and agreed with the Apps coordinator: who may read the mark, who may change it, what Files does when it is taken back while a folder is open
- [ ] Seen in the image test: an administrator changes it for themselves and for another account; someone else switches it on for themselves only with an administrator's password, and never for another account; a wrong password or a cancelled question changes nothing
- [x] Read by both outside harnesses before it is merged, as every change of the account service

## Log

- 2026-12-26T10:49Z reworded the goal; it was:
  - An administrator can allow one account of the computer to change its own app data in Files (Show App Data, D525), and take that back.
  - The owner, 2026-12-26: "We need a way for admins to enable it for other users, otherwise a user could get stuck."
  - What the base brings: a mark for each account, kept outside the person's folder, that only an administrator can change. Files and Settings read it. It is off for a new account.
  - The same kind of mark is planned for dev mode (T826, D420), so both are designed together.
  - The mark lets Files offer changes. It gives nobody a view of another person's files.
- 2026-12-26T10:49Z reworded item 2 of 'Done when'; it was: Only an administrator can change it, for themselves or for another account, seen in the image test
- 2026-12-26T10:49Z reworded the title; it was: Accounts: an administrator allows an account to change its own app data
- 2026-12-26T10:49Z reworded the goal; it was:
  - Each person has one switch in their own Settings that lets them change their own app data in Files (Show App Data, D525). Someone who is not an administrator needs an administrator's password to switch it on.
  - The owner, 2026-12-26: "We need a way for admins to enable it for other users, otherwise a user could get stuck."
  - The owner, 2026-12-26, a little later: "In terms of UI, what about: each user can do it for themselves, but a non admin user needs an admin user password confirmation to enable?"
  - What the base brings:
  - A mark for each account, kept outside the person's folder. It is off for a new account. Files and Settings read it.
  - The person asks for a change of their own mark. An administrator's request is done at once. For anyone else the system asks for an administrator's password first. Switching it off needs nobody.
  - The question is the one designed for a restart with someone else signed in (D422, T878, second stage), so this comes after that.
  - The same kind of mark is planned for dev mode (T826, D420), so both are designed together.
  - The mark lets Files offer changes. It gives nobody a view of another person's files.
- 2026-12-26T10:49Z reworded item 2 of 'Done when'; it was: Seen in the image test: an administrator switches it on for themselves, someone else only with an administrator's password, nobody for another account, and a wrong password or a cancelled question changes nothing
- 2026-12-26T10:49Z reworded the title; it was: Accounts: a switch to change one's own app data, with an administrator's password for everyone else
- 2026-12-26T23:07Z From Apps' review (T1829), to answer in the design:
  - Files needs to know its own switch as it is now, apart from who may change it.
  - Seen off, or not readable: both windows give up their pending edits at once, even if it is switched on again right after.
  - The design must say what happens to a change that was already sent when the switch goes off. Files does not assume that it is undone.
- 2026-12-27T17:00Z started
- 2026-12-27T17:00Z The interface is being written: the field in the accounts file, the call, and what each caller hears. Apps and Kit see the words before anything is built.
- 2026-12-27T17:05Z The words are drafted, for Apps and Kit to read. Nothing is built or pushed.
  - Each row of the accounts file says whether the switch is on (app_data_changes). One call, SetAppDataChanges, sets it without a password.
  - An administrator sets anybody's. Anyone else only switches their own off. Their own on is not_allowed until the desktop can ask for an administrator's password (T878, second stage).
  - Files' three questions are answered in the draft. A quick off and on that Files did not see shows in the row's revision.
  - Dev mode would get a call of its own, since its rules differ. Nothing of it is built.
  - Checked: the interface file is well formed, and Kit's reader of today reads all 18 example lists.
- 2026-12-27T17:11Z The words are with Apps and Kit: one field in each row of the accounts file, one word in what the reader may do, one call without a password.
  - A person who is no administrator switches it off alone, and on once the desktop can ask for an administrator's password. Built after their answers.
- 2026-12-27T17:11Z Apps agrees, with one correction that is taken: the call carries the row's revision, as every other one does. Switching on needs the current one, switching off holds in any case.
  - It is being built.
- 2026-12-27T17:16Z The words are settled: SetAppDataChanges(account, revision, app_data_changes).
  - Switching on needs the row's revision, else changed, so that an old press never undoes a later off. Switching off holds with any revision. What is so already stays.
  - The build has begun: the record's field, the call and the row are written, and the unit tests are being run.
- 2026-12-27T17:22Z Built and pushed to base/app-data-switch (a72bd1006): the record's field, the call, the row, the examples, and AC11 to AC13 for the image.
  - Before the push: the 319 unit tests of the account service, the image build's own 154, the harness's 136, service-check sources and the interface's form, all without a fault. log-lines is on the joint branch and not here yet; no new line of mine uses what it refuses.
  - Root tests and the image run now. Part AC is started on the image by hand, since a push can only name the accounts tests as a whole.
- 2026-12-27T17:23Z Built and pushed (a72bd1006 on base/app-data-switch): 319 unit tests, 136 of the test tools' own.
  - Running: the root tests (52144269156), the image with part AC (52144269343).
  - Both outside readings start now, together with the two language fields of T172 that it lies on.
- 2026-12-27T17:37Z The root tests passed on a72bd1006: 77 on GitHub (run 52144269156), and here the two that GitHub leaves out.
  - The image is still being built. Part AC starts on it by itself.
- 2026-12-27T17:45Z Review points repaired, with their tests, each seen red first. 321 unit tests pass. Not pushed yet: it goes up in one push with T172's repairs.
  - Part AC runs on the image of a72bd1006 meanwhile (run 52146851531).
- 2026-12-27T17:55Z Part AC passed on the image of a72bd1006 (run 52146851531): AC1 to AC13, every line. The call took 0.04 s at most.
  - An administrator sets the switch for themselves, for somebody signed in and for somebody signed out. Anybody else only switches their own off. A service killed in the middle finishes it, and a copy written by hand into the folder counts for nothing.
  - Next: T172's repairs are merged in, then one push with the full run.
- 2026-12-27T18:30Z T172's repaired head is merged in and pushed as a124b262c, with every job (run 52152607280; root tests 52152607177).
  - On the merged state 328 unit tests and the image build's own 156 pass, and service-check sources.
  - The new AC tests also run on the older image (run 52152664264), where the repaired case has to fail.
- 2026-12-27T18:44Z The new check was seen red on the image without the repair, run 52152664264.
  - There an old press beside a removal under way waits 10 s and is told busy. The check wants changed within a second.
  - Every other check of the part passed.
- 2026-12-27T18:47Z The tests as root are green on the merged head, run 52152607177: 77 of 77. The full run 52152607280 is still going.
- 2026-12-27T19:11Z The full run 52152607280 has one red group so far: integrity update, a second start of 23.4 s against 18 s.
  - The coordinator read it: that machine's disk was slow, it is not this change.
  - When the run has ended and nothing else is red, only that group is started again.
- 2026-12-27T19:22Z The full run 52152607280 has ended with one red group, integrity update, the one already read.
  - Everything else is green on both architectures: AC1 to AC13 with the new lines, and G25 for T172.
  - On the repaired image an old press beside a removal is told changed after 0.003 s, where the old one waited 10 s.
  - Only the red group is started again.
- 2026-12-27T19:22Z Put right: the tests of that run are on x86_64 only. On aarch64 the image was built and its sources checked, nothing more.
- 2026-12-27T19:29Z The full run on a124b262c is read: every check of the accounts passes, AC1 to AC13. One group is red for the hosted machine's slow disk, not for this change. In the fourteenth joint branch, run 52159072118.
- 2026-12-27T19:34Z The full run 52152607280 is green as a whole at its second attempt. The slowest start of the update group took 9.9 s, the limit is 18 s.
- 2026-12-27T20:50Z checked: The interface is written and agreed with the Apps coordinator: who may read the mark, who may change it, what Files does when it is taken back while a folder is open
- 2026-12-27T20:50Z checked: Read by both outside harnesses before it is merged, as every change of the account service
- 2026-12-27T20:50Z On main with the fourteenth joint branch: the base's half and what Settings and Files read of it (T2144, T2154). Left: the desktop's question for a person who is no administrator.
- 2026-12-28T11:36Z blocked: Left: an administrator's password in place of one's own, for a person who is no administrator. It is the second half of the desktop's question (T878), whose wording is with the desktop now.
- 2026-12-29T18:21Z The task it named (T878) is closed. What is left is the wording of the question for a person who is no administrator; the desktop's coordinator is asked again.
- 2026-12-29T18:29Z Kit has built the question for an administrator's password (T2380); it comes with their 75th version. Then: a second account that is no administrator switches it on, and a restart with another person signed in, on an image.
- 2026-12-29T18:52Z blocked: Waits for image 30 (T2637), whose desktop has the question for an administrator's password; then tried with a second account
- 2026-12-31T04:34Z blocked: Left: the password question tried on an image with a second account.
