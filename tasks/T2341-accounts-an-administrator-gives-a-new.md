---
id: T2341
title: Accounts: an administrator gives a new password to somebody who forgot theirs
status: done
owner: t1813-accounts
area: os
created: 2026-12-28
updated: 2026-12-29T00:02Z
parent: T1813
---

## Goal

Somebody who forgot their password gets a new one from an administrator of the computer, and their files are still there.

The owner on 2026-12-28, answering T1899: "In general, we should probably let admins reset passwords for non admins."

Today only the person's own recovery key helps. An administrator cannot open another person's folder (D158).

## Choice

Should the person who manages a computer be able to set a new password for somebody who forgot theirs, if that also lets them get into that person's files?

You were right, my last three versions were bad. This one was written with the help of another agent, and tested on a reader who knew nothing about it. The point about who sees the recovery key is gone: there is nothing to decide in it.

Anna manages the family computer. Ben, another adult, has an account on it.

Ben forgets his password. Today only his recovery key can help him: a long code that he was told to write down when he got his account. If he has lost that too, he never gets his files back. Anna cannot help him.

If Anna can set a new password for Ben, he gets everything back. But she could also do that without being asked, sign in as Ben and read his files. The computer would tell Ben that she did it, but only afterwards.

You told me two things: administrators should be able to reset passwords, and nobody should get into another person's files. Both together are not possible, so which one counts here?

Yes, but Ben can switch it off (my recommendation).
- Anna can help him from the start, and the computer tells him so when he first signs in.
- If Ben does not want that, he switches it off for his own account. Then Anna cannot get in, and only his recovery key can save his files. Only Ben can switch it back on.
- A child cannot switch it off.

Only for children.
- Anna can help a child who has an account. She can never get into Ben's.
- If Ben loses both his password and his recovery key, his files are gone.

Yes, always.
- Ben can always be helped, but he cannot keep Anna out.

I recommend the first because people do forget passwords, and an adult who wants full privacy can still have it.

1. Yes, but each adult can switch it off for their own account
2. Only for children's accounts
3. Yes, always
4. I answer in my own words

Lean: 1

## Answer

- 2026-12-28T10:05Z option 1: Yes, but each adult can switch it off for their own account; Also to help with the flows: 1. When an admin creates a new account, they see the recovery key. The new user doesn't see it on first use. 2. When a non-child enables advanced protection, they see a new recovery key (that the admin doesn't have) and can write it down at this time.

## Done when

- [x] The owner has said for whom it works
- [x] The design says where the second key lies and what somebody with the computer in hand gains by it, read by both outside readers
- [x] A reset with an administrator's password keeps all files, the old password opens nothing, and the person is told at their next sign-in, each shown by a test

## Log

- 2026-12-28T09:16Z asked: Somebody forgets their password: for whom may an administrator set a new one? You said that administrators should probably be able to do this. It changes a rule of yours, so I ask before it is built. How it is today: each person's files are locked with their own password. Nobody else can open them, an administrator neither. That is your rule of December 16 ("I don't think we'll allow cross user data access at all."). Who forgets their password has one way back, the recovery key: a long code that they were shown once and should have written down. Without it their files are lost. What a reset needs: the computer keeps a second key to that person's files, and an administrator's password releases it. So an administrator who can set a new password can also read the files, by setting one and signing in as that person. An example: Paul is the administrator, Marie is not. Marie forgets her password. Paul types his own, gives her a new one, and all her files are there. Paul could do the same when Marie has not asked. He cannot do it unseen: her old password stops working, and her screen tells her. On Windows and on a Mac an administrator can do this too. a) For whom does it work? - Recommended: for everybody who is not an administrator. The person is told so at their first sign-in. An adult can switch it off in Settings for themself, and then only their recovery key helps. In a child's account, and on a computer of an organization, only an administrator can switch it off. - What it costs: somebody who shares a computer with an administrator they do not trust has to know about that switch. b) Who sees the recovery key of a person whom an administrator adds? - Recommended: only that person, at their first sign-in. If the administrator saw it, they could sign in as that person for good, without anybody noticing. (1: Both as recommended; 2: A reset only for children's accounts, everybody else has their recovery key; b as recommended; 3: A reset for everybody who is not an administrator, and nobody can switch it off; b as recommended; 4: I answer point by point)
- 2026-12-28T09:18Z priority: high
- 2026-12-28T09:20Z reworded: When somebody forgets their password, may an administrator give them a new one? You said probably yes. Please confirm one consequence first: an administrator who can do this can also read that person's files. They set a new password and sign in as that person. Today nobody can, by your rule of December 16: "I don't think we'll allow cross user data access at all." Without it, a forgotten password can cost all files. The only other way back is the recovery key, a long code that each person is shown once and has to write down. An example: Paul is the administrator. Marie forgets her password. Paul types his own, gives her a new one, and her files are all there. Paul could also do it when Marie has not asked. He cannot do it unseen: her old password stops working, and her screen tells her. Windows and macOS let an administrator do this too. a) For whom does it work? - Recommended: for everybody who is not an administrator. They are told at their first sign-in. - An adult can switch it off for themself. For a child, and on a computer of an organization, only an administrator can. - What it costs: somebody who does not trust their administrator has to know about that switch. b) When an administrator adds a person, who sees that person's recovery key? - Recommended: only the person, at their first sign-in. An administrator who saw it could sign in as them for good, without anybody noticing. (1: Both as recommended; 2: Only for children's accounts; b as recommended; 3: For everybody who is not an administrator, and nobody can switch it off; b as recommended; 4: I answer point by point)
- 2026-12-28T09:44Z answered: option 4 (I answer point by point); I don't understand B. If the admin can already reset the password, what does it change if they can see the key?
- 2026-12-28T09:46Z asked: When somebody forgets their password, may an administrator give them a new one? You asked what b) changes, if an administrator can reset the password anyway. It changes whether the person can notice. An example: Paul is the administrator, Marie is not. - With a reset, Paul has to replace Marie's password. Hers stops working, so she finds out the next time she signs in. - With Marie's recovery key, Paul signs in as her and changes nothing. Her own password goes on working, and nothing tells her. The key also stays good after she picks a new password. So I would never show it to him. It costs nothing: Marie sees her key at her own first sign-in, and Paul does not. I do it that way unless you say otherwise, and there is nothing left to decide in b). What I still need from you is for whom a reset works. An administrator who can reset a password can also read that person's files, because they can then sign in as them. Today nobody can, by your rule of December 16: "I don't think we'll allow cross user data access at all." Without a reset, a forgotten password and a lost recovery key together cost all files. Everybody who is not an administrator, with a way out (recommended). - They are told about it at their first sign-in. - An adult can switch it off for themself. For a child, and on a computer of an organization, only an administrator can. - What it costs: somebody who does not trust their administrator has to know about that switch. Children only. - Nobody can get into an adult's files. - What it costs: an adult who has lost both the password and the recovery key loses their files. Everybody who is not an administrator, with no way out. - The simplest to explain, and close to what Windows and macOS do. - What it costs: an adult who shares a computer cannot keep their files from its administrator. (1: Everybody who is not an administrator; an adult can switch it off for themself; 2: Only children's accounts; 3: Everybody who is not an administrator, and nobody can switch it off; 4: I answer point by point)
- 2026-12-28T09:53Z answered: I still understand 0% of your explanation. This is really not acceptable. Please explain this WAY better, or get some help from another agent or something.
- 2026-12-28T10:03Z asked: Should the person who manages a computer be able to set a new password for somebody who forgot theirs, if that also lets them get into that person's files? You were right, my last three versions were bad. This one was written with the help of another agent, and tested on a reader who knew nothing about it. The point about who sees the recovery key is gone: there is nothing to decide in it. Anna manages the family computer. Ben, another adult, has an account on it. Ben forgets his password. Today only his recovery key can help him: a long code that he was told to write down when he got his account. If he has lost that too, he never gets his files back. Anna cannot help him. If Anna can set a new password for Ben, he gets everything back. But she could also do that without being asked, sign in as Ben and read his files. The computer would tell Ben that she did it, but only afterwards. You told me two things: administrators should be able to reset passwords, and nobody should get into another person's files. Both together are not possible, so which one counts here? Yes, but Ben can switch it off (my recommendation). - Anna can help him from the start, and the computer tells him so when he first signs in. - If Ben does not want that, he switches it off for his own account. Then Anna cannot get in, and only his recovery key can save his files. Only Ben can switch it back on. - A child cannot switch it off. Only for children. - Anna can help a child who has an account. She can never get into Ben's. - If Ben loses both his password and his recovery key, his files are gone. Yes, always. - Ben can always be helped, but he cannot keep Anna out. I recommend the first because people do forget passwords, and an adult who wants full privacy can still have it. (1: Yes, but each adult can switch it off for their own account; 2: Only for children's accounts; 3: Yes, always; 4: I answer in my own words)
- 2026-12-28T10:04Z reworded item 1 of 'Done when'; it was: The owner has said for whom it works, and who sees a new person's recovery key
- 2026-12-28T10:04Z Asked again in plain words, written with another agent's help and tested on a reader who knew nothing about it.
  - Settled by the coordinator, and no longer in the question: the recovery key of a new person is shown to that person alone, at their first sign-in.
- 2026-12-28T10:05Z answered: option 1 (Yes, but each adult can switch it off for their own account); Also to help with the flows: 1. When an admin creates a new account, they see the recovery key. The new user doesn't see it on first use. 2. When a non-child enables advanced protection, they see a new recovery key (that the admin doesn't have) and can write it down at this time.
- 2026-12-28T10:06Z checked: The owner has said for whom it works
- 2026-12-28T10:06Z Answered by the owner and recorded as D464. It goes to whoever builds the fourth stage of T1813, first as a design.
  - An administrator can give a new password to somebody who is not one. An adult turns that off with advanced protection.
  - The administrator who adds a person is shown that person's recovery key. The new person is not.
  - Turning on advanced protection shows a new recovery key, and the old one opens nothing any more.
- 2026-12-28T10:10Z started
- 2026-12-28T10:13Z The design is written and with the coordinator, for both outside readers. Nothing is built.
  - Each folder that allows it gets a third key, which only an administrator's password releases. Advanced protection destroys it and gives the person a new recovery key.
  - An administrator never has such a key, so none can reset another one. Whoever stops being an administrator stays protected.
  - Every use is kept in a list that no call can clear, and the person is told at their next sign-ins.
  - Four points are to be decided first, among them a new password with one's own recovery key.
- 2026-12-28T10:20Z priority: cleared
- 2026-12-28T10:21Z The coordinator accepts the design with five changes before the readers get it. A new password with one's own recovery key is decided: yes. The age groups (T2340) and the binding of the machine area (T2362) are conditions for the first release.
- 2026-12-28T10:24Z The coordinator's five changes are in the design, which is ready for both outside readers. Nothing is built.
  - The locking uses OpenSSL's own HPKE, which the base already has, so no new library is needed. A small trial on OpenSSL 3.5.9 did what the design asks; not yet tried inside the image or on x86_64.
  - Keeping the recovery key itself in place of a third key was compared and set aside: it would go on opening the account after the way in is taken out.
  - The first release that has this needs T2362 and T2340 too.
- 2026-12-28T10:43Z The coordinator accepts the changed design and starts both outside readers on it. It stays as it is until their findings come.
  - Decided: a new administrator makes a recovery key of their own before they can give others a new password. The right itself counts at once.
  - A third condition for the first release that has this: no earlier version for people that keeps no list of entries.
- 2026-12-28T10:44Z The design is written and read by the coordinator. Both outside readers have it now.
  - A new administrator makes a recovery key of their own before they can give others a new password.
  - Building waits for the readers. The change before it, showing the recovery key to whoever adds a person (T1813), begins now.
- 2026-12-28T11:11Z Both outside readings and the coordinator's decisions on them are read whole. Six points go back to the coordinator before the page is written anew, among them who makes the computer's key pair where accounts exist already.
  - The page is written after the answer; stage 4 of T1813 goes on meanwhile.
- 2026-12-28T11:19Z The design is written anew after the coordinator's decisions, and is with the coordinator to read. Nothing is built.
- 2026-12-28T11:22Z The coordinator has accepted the design. It is built once stage 4 of T1813 is green and what its readers find is repaired; the finished code then goes to both outside readers.
- 2026-12-28T11:34Z The page is written anew after both outside readings and accepted. Building starts when stage 4 of T1813 is green.
- 2026-12-28T12:47Z The administrators' pair, its copies and the list of events are written as a first piece on base/account-reset, local, work in progress.
  - It is not compiled as it stands and none of its tests has run. The session ends here; the next steps are in the handoff.
- 2026-12-28T12:56Z started
- 2026-12-28T13:09Z assigned: t1813-accounts
- 2026-12-28T13:32Z The account service has the third key, the reset, advanced protection, the list of events and the calls for them, with unit tests, the interface file, its examples, spec 26 section 18.5 and image tests AC16 to AC18. Nothing of it is compiled yet: the first compile waits for the shared build lock.
- 2026-12-28T13:38Z Two sentences on what a person sees are in the design: an administrator who types their own recovery key is told that the password is not right and what to do instead, and a reset with the password that the person already had is told like any other. Neither goes against the owner's answer.
  - 35 deliberate faults are written and apply to the code. The first compile still waits for the shared lock.
- 2026-12-28T13:55Z The first compile of the whole stage found one error, in a test's own code, and it is mended.
  - The second compile, with the quick tests in the same turn, waits in the shared light queue since 13:52Z with eight jobs before it.
  - Meanwhile: the source checks on this tree, 36 passed, 0 failed, 3 not run here (they need Linux). All 35 deliberate faults still fit the code. No unit test of this stage has passed yet.
- 2026-12-28T14:06Z The whole stage compiles, and the quick groups of unit tests pass: 170 passed, 0 failed (2 need root and run in the hosted job). It is committed on base/account-reset, local.
  - The searches over every crash point, the rest of the crate's tests and the build with the deliberate faults are queued in the shared light lock.
- 2026-12-28T14:22Z The searches over every crash point: 70 of 71 pass, in 206 s.
  - The one that failed was right: the code let root's own password request take the recovery key too, and the design gives that to a person's own request alone. Mended in the code, the test is as it was. The next run is queued.
- 2026-12-28T14:44Z The mended code compiles and the quick groups pass: 170 passed, 0 failed. The rest of the crate passed before the mending: 148 passed, 0 failed.
  - It is committed as f89415a08 on base/account-reset, local, with stage 4's last commit merged in, and waits for the coordinator's reading.
  - After that: the push, and eight hosted jobs side by side (the crash searches and the rest of the crate, the same without user names, the 35 deliberate faults).
- 2026-12-28T14:53Z The stage is one signed commit, 1426e26a4, read by the coordinator and pushed to base/account-reset. Source checks: 36 passed, 0 failed, 3 not run here.
  - Eight hosted jobs run side by side: the whole crate, the same where no user has a name, and the 35 deliberate faults in six parts.
  - The texts for the two outside readings are prepared. They wait for the jobs.
- 2026-12-28T15:00Z The first eight hosted jobs were red by a fault of the jobs themselves: the container's own user has the number that the tests give to their second account. Not one deliberate fault has run in them.
  - They are corrected and started again. The branch is as it was.
  - One more test is red there and is looked into: it is not of this stage's code.
- 2026-12-28T15:18Z Both outside reviews of the new password by an administrator are read. Twelve points are being repaired, most of them small.
  - Next: the coordinator reads the repairs, then a run on the image, after tonight's landings.
- 2026-12-28T15:42Z Review points repaired: two signed commits on base/account-reset, 9c6fa785a and f2fb6c43e. Not pushed yet: the coordinator reads the range first.
  - Tests on the last commit, debug build on aarch64: 174 quick ones and all 76 of the steps pass. Each repair was taken out once, and its test was red then.
  - Hosted jobs on the commit before (1426e26a4, x86_64): every test passes but one about memory in an unoptimized build. That one is looked at apart.
- 2026-12-28T15:44Z The coordinator has read both commits and approves them (f2fb6c43e). They are pushed once, merged with the twentieth joint branch, so that the image run shows what lands.
  - The test about memory is explained: a library leaves something behind in an unoptimized build alone, and the image is optimized. The change for test builds comes with T1940.
- 2026-12-28T15:51Z The 35 faults put into the code on purpose have all been looked at. Three were caught by no test: one went with the repairs, and two have a test now, each seen red: the check of the folder at a reset, and the form of the new password.
  - One local commit, tests alone (1e215db47).
- 2026-12-28T16:40Z Review points repaired, committed on the work branch and not pushed yet.
  - Run on it: the quick unit tests, the searches over every crash point, check-sources. The image tests AC16 to AC18 run with the push.
- 2026-12-28T17:02Z The repairs of the review points are read and approved. A last short look by the same reader follows, then it waits for the twentieth joint branch.
- 2026-12-28T17:04Z The local commits of the work branch have new messages and so new numbers, with the same content: 9c6fa785a is 1645e1f7b, f2fb6c43e is 67e62b7f3, 1e215db47 is ab7364fdb. The head is 772c2f551. Not pushed yet.
- 2026-12-28T17:58Z Review points repaired, in one local commit more (e0d49149d). Run on it: the quick unit tests, the `steps::` tests with their searches, one test as root, check-sources. Not pushed yet.
- 2026-12-28T17:59Z The last review points are repaired and read (e0d49149d). One new word in a person's own list, own_password, is told to Kit and Apps. Next: one image run with the accounts tests, once the twentieth is on main.
- 2026-12-28T18:42Z Ready, and waits for one thing: tonight's landing on main (its full run ends at about 19:20Z). This piece is merged onto that and gets its own run then.
- 2026-12-28T19:28Z Merged main (the eighteenth to twenty-first) and T2409's branch. The service's logic and its tests had no conflict; spec 26 keeps both sides' lines, and Kit's copy of the examples is the base's.
  - check-sources: 37 passed, 4 need Linux. The service's own tests: 326 passed, and the root test of a sign-in passes with both additions.
- 2026-12-28T19:41Z Pushed d2a9fcea5: run 52370949492, the x86_64 image and the accounts tests. AC16 to AC18 run on an image for the first time.
- 2026-12-28T19:47Z Read AC1 to AC18 against the merged service while the image builds: AC7, AC13 and the time limits of three new requests do not fit yet, so they will be red in run 52370949492. Repaired in the tests, local, not read yet.
- 2026-12-28T19:48Z Pushed 3440e6b8c, repairs of the accounts tests and three time limits, without a run of its own. The accounts tests are started on it by hand once the images of run 52370949492 are there.
- 2026-12-28T20:15Z Kit's newest list reader on main reads this branch's examples: 33 of 34 tests, the last one red by the order of the lines in a copy that goes when this lands. The image is still being built.
- 2026-12-28T20:23Z In the twenty-second joint branch, whose full run is 52378108775 since 20:22Z. Its rows are read when that run's tests have ended.
- 2026-12-28T20:56Z Both accounts runs read (52370949492 on the image, 52378083140 by hand on 3440e6b8c): AC1 to AC17 are green.
  - Two rows are red by the tests' own fault: LK1 did not expect the note that an unlock with the recovery key leaves, and AC18 did not start the service again.
  - The repair is a commit of the tests alone, with the measured times; it waits for the coordinator's reading.
- 2026-12-28T21:00Z The tests' repair is approved and pushed (fa8490ba8). Run by hand 52384335511 judges it: parts AC and HC alone, on the image that is there.
- 2026-12-28T21:18Z Run by hand 52384335511 on fa8490ba8: all 20 rows of part AC and all 18 of part HC are green, LK1, AC17 and AC18 with them.
  - Switching advanced protection on took 0.07 s after the confirmation; the limit is 3 s.
- 2026-12-28T21:59Z The root tests' workflow (accounts-root) was red on every branch with this work, in one test: the hosted runner's OpenSSL was older than a function that the service uses; our image has it.
  - Its jobs run on the newer runner image now (6ae55ed58). Run 52394335637 shows whether all root tests are green there.
- 2026-12-28T22:24Z The root tests' run 52394335637 on the newer runner was red in two other tests. The cause is in the tests' own stand-in script, which the newer runner's basic tools do not run as the older one's do; the service does not use them.
  - Now only the one test that needs the newer OpenSSL runs there (1cf65df394, run 52397775626); all others are back on the runner where they passed.
- 2026-12-28T22:37Z The root tests are green on 1cf65df394 in all five jobs (run 52397775626). The branch lands with the twenty-second joint branch.
- 2026-12-28T23:06Z The account service's root tests run on one kind of hosted machine again, the newer one (branch base/root-tests-2604, one commit from 1cf65df394, tests only, not pushed: the coordinator reads it first).
  - The two tests that had failed there did so for tools of that machine, not for the service. The six tests that lean most on the repaired part pass on the build machine; the proof on the hosted one is the run after the push.
- 2026-12-28T23:10Z The branch base/root-tests-2604 is read and pushed (21a5f38819).
- 2026-12-29T00:02Z checked: The design says where the second key lies and what somebody with the computer in hand gains by it, read by both outside readers
- 2026-12-29T00:02Z checked: A reset with an administrator's password keeps all files, the old password opens nothing, and the person is told at their next sign-in, each shown by a test
- 2026-12-29T00:02Z done

## Result

On main (463cddb27f, full run 52404729987). An administrator gives a new password, the files are kept, the old one opens nothing, and the person is told (AC16 to AC18). Advanced protection switches it off for oneself. The pages in Settings and the lock's words are Kit's and Apps' next.
