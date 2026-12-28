---
id: T1817
title: Setup — Keep first account confirmation and the sign-in handoff together
status: done
owner: t1817-first-account
area: kit
created: 2026-12-26
updated: 2026-12-27T20:51Z
parent: T497
---

## Goal

Apps needs a typed way for the system setup program to follow first-account creation through sign-in (D528, OS T863 and T1757, spec 26 section 6.9). Only the system handles secrets. Personal Onboarding starts after actual sign-in.

For example, the person confirms their recovery step. If the answer arrives, the system can continue on that connection. If the answer is lost, setup checks the current account state. It cannot assume who is signed in or start again on its own.

## Done when

- [x] Agree with OS and Apps on a setup-only interface. Keep the one operation together through confirmation and a single handoff. Keep passwords and the recovery key out of general app state, saved drafts, logs and the personal app.
- [x] Distinguish progress from the final result and a missing reply. Expose a way to check the current state after interruption. Never repeat a submission automatically. Leave the session and fallback sign-in screen with the system.
- [x] Give Apps a repeatable example with generated stages and no secrets. Cover a lost confirmation, restart, a late result from the previous visit and a failed handoff. State which installed checks remain.

## Log

- 2026-12-26T22:38Z assigned: t1817-first-account
- 2026-12-26T22:38Z Taken by Kit. First a page, kit/docs/proposals/first-account.md: the interface with a worked example, every way it can end, where the password and the key are held, the stand-in for Apps. OS and Apps read it before any code; the code goes to both outside readers.
- 2026-12-26T22:43Z started
- 2026-12-26T22:43Z Read: spec 26 sections 6.9 and 18.4, D528, the service's code on main, the lock's design, our calls to services. The first ten lines are with the coordinator; the page is being written.
- 2026-12-26T22:46Z The page is ready to be read: kit/docs/proposals/first-account.md on kit/t1817-first-account (ab42b6e9c). No code.
  - One operation with eight states, each with its own moves; every way it can end; where the password and the key are held; the stand-in; the checks; three questions for OS and four for Apps.
  - Nothing in it was tried: it is from reading the service's code and ours.
- 2026-12-26T22:47Z The page is read and accepted (ab42b6e9c, kit/docs/proposals/first-account.md). It lands with the next build. OS has questions 1 to 3, Apps 4 to 7. No code before both have answered.
- 2026-12-26T22:47Z blocked: OS's and Apps' answers to the page's seven questions
- 2026-12-26T22:48Z OS has read the page: yes to its three questions. not-new on this socket ends the setup, the unit gets no core dump and no KIT_ variable, and one file beside the service's code lists every line of the socket for both sides' tests. The code goes to both outside readers. Open: Apps' four answers.
- 2026-12-26T22:49Z unblocked
- 2026-12-26T22:49Z Apps has read the page too: yes to its four questions. The key's page is the last press, Back asks first, the password is typed again after an undone creation, and there is no Copy button. The code begins: the operation, its hook, the stand-in and the nine checks. It goes to both outside readers before it lands.
- 2026-12-26T22:49Z OS and Apps have agreed; their answers are in the page (bd7d7af40). The code begins on kit/t1817-first-account, by the coordinator's word.
- 2026-12-26T23:01Z The code is written: the operation, `useFirstAccount`, the stand-in and the checks, in `kit/packages/system`.
  - Read for `signin`: `os/accounts/src/first.rs` and `greet.rs` on `base/setup-starts` at `ae2218963`; for every line of the socket, `os/accounts/first-account.jsonl` there at `5e217e1b5`.
  - The tests read the service's own file when the tree has it, and a copy only when it does not.
- 2026-12-26T23:11Z The code's head is `46c51dc9e`. In Node on the Mac: types good, 45 of 45 of the new tests.
  - A hosted Linux job on the commit before it (gh-52022004249): 44 of 44, and 30 repeats with none red.
  - One of the page's nine faults did not turn its check red, on either system: "the connection's error taken first".
  - Node gives what was received before it tells of the reset, so that mistake costs nothing.
  - What does lose the answer is the password in a write of its own: the check is red with that, and the page says so now.
  - The final faults run now, on the Mac and in a second hosted job (gh-52023098239).
- 2026-12-26T23:19Z Ready for the coordinator's reading: `kit/t1817-first-account` at `46c51dc9e`.
  - 45 of 45 on the Mac and on hosted Linux (gh-52023098239), and 30 repeats there with none red.
  - Each of the page's nine faults turned its check red on both, and so did six for the checks beside them.
  - Not run: the real service, the image, a whole kit run, an outside reader.
- 2026-12-26T23:28Z The page has one clause more, by the coordinator's word: `not-new` said to `create` does not end the setup, so `state` is asked after it (4d3eeb043). The code is unchanged since `46c51dc9e`, which both outside readers have now.
- 2026-12-26T23:28Z The code is read by the coordinator (46c51dc9e) and is with both outside readers since 23:26Z.
- 2026-12-26T23:28Z OS has settled when `state` is asked: at the start, and after a connection that closes once `confirm` was sent. A connection that closes during `create` or while the key is shown needs none. The code at `46c51dc9e` does that already, so nothing changes. Waiting for the outside readers' findings.
- 2026-12-26T23:37Z Both outside readers are through, and the coordinator has judged their points: ten repairs in the operation, three in the page and its example, two in the stand-in. Started.
- 2026-12-26T23:45Z All fifteen points are repaired, at `a776f1dbd`: 58 of 58 in Node on the Mac, types good.
  - The new checks were run over the code as the readers had it (`46c51dc9e`) and are red there, each of them.
  - Now each repair is taken out by itself, 38 faults with the page's nine: on the Mac, and in a hosted job on x86_64 (gh-52026895498) and on arm64 (gh-52026901593).
- 2026-12-27T00:33Z Both hosted jobs ended at their limit of 45 minutes, and are no result for most of the faults.
  - On both types the clean code passed: 58 of 58, and 30 repeats with none red. The first four faults were caught, and the fifth hung, on the Mac too.
  - The fault was at fault, not the code: it left every abandoned question of `state` able to start new ones without end. It is narrowed, each run has a time limit, and all 38 are run again.
- 2026-12-27T00:45Z All repairs are proven, at `a776f1dbd`.
  - 58 of 58 on the Mac, on hosted x86_64 (gh-52032558805) and on hosted arm64 (gh-52032567143), with 30 repeats on each hosted type and none red.
  - 38 faults, each put back by itself: every one turned its named check red, on all three.
  - Not run: the real service, the image, a whole kit run. The coordinator joins the branch.
- 2026-12-27T01:31Z checked: Agree with OS and Apps on a setup-only interface. Keep the one operation together through confirmation and a single handoff. Keep passwords and the recovery key out of general app state, saved drafts, logs and the personal app.
- 2026-12-27T01:31Z checked: Distinguish progress from the final result and a missing reply. Expose a way to check the current state after interruption. Never repeat a submission automatically. Leave the session and fallback sign-in screen with the system.
- 2026-12-27T01:31Z checked: Give Apps a repeatable example with generated stages and no secrets. Cover a lost confirmation, restart, a late result from the previous visit and a failed handoff. State which installed checks remain.
- 2026-12-27T01:31Z On main (bdbc2b254), with its page, its stand-in and its checks on both processor types.
  - It stays open until it has met the base's own service, which is not on main yet.
- 2026-12-27T03:11Z blocked: the base's side of the setup on main (T1757). Then the tests read the service's own file of lines and our copy goes, and the operation is tried against the real service.
- 2026-12-27T09:01Z unblocked
- 2026-12-27T09:01Z The base's half is on main (T1757, cea48e6ac). What is left of ours goes on: the tests read the service's own file of lines and our copy goes; the page is read against os/docs/setup.md.
- 2026-12-27T09:01Z started
- 2026-12-27T09:05Z The rest is written, on `kit/t1817-rest` at `8382b54a1`: 60 of 60 in Node on the Mac.
  - The tests read the service's own file of lines, our copy is gone, and a change of that file starts the workflow. The test jobs have the whole tree.
  - After a start again the first page says so if a key had been shown before; the page of the design follows what is built.
  - The faults run on the Mac and on hosted x86_64 (gh-52085477779) and arm64 (gh-52085489413).
- 2026-12-27T09:05Z What the trial against the real service on an image has to show:
  - From the first start to the signed-in person, and the key that was shown opens the folder at a later sign-in.
  - Started again with the key on the screen, the program and then the computer: the computer is new, and the first page says that the key shown before opens nothing.
  - The service ended during `confirm` and during `signin`: never a picture that stays, and neither secret in the journal or the setup's folder.
- 2026-12-27T09:13Z The rest is proven, at `8382b54a1` on `kit/t1817-rest`.
  - 60 of 60 on the Mac, on hosted x86_64 (gh-52085477779) and on hosted arm64 (gh-52085489413), with 30 repeats on each hosted type and none red.
  - 47 faults, each put back by itself: every one turned its named check red, on all three.
  - The package's whole suite on both hosted types: 287 pass, 1 skipped, none red.
  - Not run: the real service, the image, a whole kit run.
- 2026-12-27T09:14Z Read whole and joined into the fortieth joint branch: 60 of 60 on both processor types and 47 of 47 faults caught. Left after the landing: the trial against the real service on an image.
- 2026-12-27T09:14Z blocked: the trial against the real service on the base team's next image; what it has to show is in the log. The rest (8382b54a1) is read and joined into Kit's next joint branch.
- 2026-12-27T10:41Z On main in 0f3579fca with the fortieth version. Left: the trial against the real service on the base team's next image.
- 2026-12-27T12:10Z The fortieth version is on an image of the base team's (run 52096882287, all green). Its setup test uses a stand-in program, so the trial needs a small program of ours in its place: the plan for it is being written.
- 2026-12-27T12:10Z unblocked
- 2026-12-27T12:15Z The plan of the trial against the real service is with the coordinator. It comes from reading the base's test, its stand-in and the service on main; nothing was run.
  - A small Node program of ours runs the operation, and a script on root's side ends the service, cuts and checks. Both are put on the test's disk, with nothing in `os/elements`.
  - Three machines and four starts, beside the base's own test (G26), show the three points of 09:05Z.
  - The base adds one test that starts them.
- 2026-12-27T12:15Z blocked: the coordinator's answer to the plan of the trial; nothing is started on the base's machine or its test workflow before that
- 2026-12-27T12:15Z The plan of the image trial is accepted: a small program of ours drives the real operation in the place of the base's stand-in; three machines, four starts; the service is ended during both steps that matter. Written now, tried against our stand-in first; the base runs it after its landing.
- 2026-12-27T12:15Z unblocked
- 2026-12-27T12:15Z The coordinator agreed to the plan (12:15Z): the trial's two files are written now, on `kit/t1817-image-trial`, and tried in Node against our own stand-in. Nothing of the base's is started.
- 2026-12-27T12:20Z The trial's two files are on `kit/t1817-image-trial` at `32b1936bd`: `program.mjs`, and root's side `guest.py`.
  - The program runs green in Node on the Mac, against a service of the test's own.
  - Root's side is tried now on a hosted runner (), with its real systemd and journal and stand-ins for the service, the sign-in screen and the session.
  - The base team has the number G30 for the test.
- 2026-12-27T12:21Z The trial's two files are on `kit/t1817-image-trial` at `32b1936bd`: `program.mjs`, and root's side `guest.py`.
  - The program runs green in Node on the Mac, against a service of the test's own.
  - Root's side is tried now on a hosted runner (gh-52107674504), with its real systemd and journal and stand-ins for the service, the sign-in screen and the session.
  - The base team gave the test the number G30; its lines in `integrity.py` are written after their eleventh joint branch has landed.
- 2026-12-27T12:30Z The dry run of the trial is written and has found its first faults, at `8a29566d4` on `kit/t1817-image-trial`.
  - Two of the dry run's checks did not see their fault at first (a program that confirms with no order, one that ends); both do now.
  - A hosted job may not act as root, so root's side is tried over a computer played by processes of one user: at-key, signed-in, confirm-ended and signin-ended are green there on the Mac.
  - Hosted runs on both processor types are under way (gh-52108805833, gh-52108812501).
  - The base's own setup test took 237 s for five starts (run 52096882287), so three machines with four starts are estimated at about 4 minutes.
- 2026-12-27T12:54Z The trial's files and their dry run are ready to read: `dbecf782e` on `kit/t1817-image-trial`.
  - The program: green on the Mac, 30 of 30 on hosted x86_64 (gh-52108805833) and arm64 (gh-52108812501), 9 faults of 9 caught.
  - Root's side, over a computer played by processes: its four parts are green, three faults of the operation are seen red, and 17 wrong computers each turn the right check red (5 of them tried on the Mac only).
  - The hosted runs were of `8a29566d4`; after it only the wording of two details changed.
  - Not run: the image, the real service, root, the unit's own locks. The base's lines (G30) are a draft outside git, estimated at about 4 minutes.
- 2026-12-27T12:54Z blocked: the coordinator's word that the base team's eleventh joint branch has landed; then G30 is written on a branch from main
- 2026-12-27T12:55Z The trial's two files and its dry run are read at dbecf782e and accepted. The machine that shows the faults red goes into the first push, beside the three normal ones; it does not land. Waits for the base's eleventh joint version on main.
- 2026-12-27T12:55Z The coordinator reads the trial's files. `5741d140f` says in the head of `guest.py` why the program is ended with SIGABRT; only comments changed.
  - The first push of G30 has the faults' machine beside the three normal ones, in a commit that does not land. Its result counts only if those three are green in the same run (the coordinator, 12:55Z).
- 2026-12-27T14:01Z unblocked
- 2026-12-27T14:01Z The base team's eleventh joint branch is on main (90c7e62ba), and G30 may start (the coordinator's word). It is written now, on a new branch from main with the accepted half (`5741d140f`).
- 2026-12-27T14:16Z G30 is written, on `base/t1817-g30` (local still, head `542a6258b`): the accepted half merged into main at 90c7e62ba, G30 in the group setup, and the faults' machine (G30F) in a last commit that does not land.
  - Two additions to `guest.py` since the coordinator read it: a red part shows the journal's last lines without the secrets, so that a red run can be read; and a part that ends early within a fault says so as its own result (seen wrong, then repaired).
  - The push waits for main's own image job (run 52119376345): the eleventh changed the framework's native module, and a branch that starts before main has saved it builds it again (os/docs/ci.md).
- 2026-12-27T14:57Z G30 is pushed: `base/t1817-g30` at `542a6258b`, base run 52126286112, with the words integrity:setup. It runs the x86_64 TEST image, then G26, G30 and the faults' machine.
  - The push waited 40 minutes for main's image job (run 52119376345, 56 minutes where 14 are usual), whose build of the framework's native module the branch now reads.
- 2026-12-27T14:58Z The coordinator read the two changes to `guest.py` and found a fault: a line was cut before the secrets were taken out, so half of one could stay at the cut.
  - Seen: 216 of the tried lines kept a part of a made-up secret; with the line cleaned first, none. Committed locally, pushed only once run 52126286112 has ended, since a push could cancel it.
- 2026-12-27T15:49Z G30's first run (base run 52126286112, `542a6258b`) is red, and says nothing about the operation yet: its program never started.
  - What held: the setup comes by itself, the drop-in is taken, and Node starts under the unit's locks. G26 is green beside it.
  - Why it is red: the trial's files were on the machine area, which the image keeps for root alone, on purpose (`secure_dir` in rouge-machine-area). The setup's user could not read the program. I had taken the folder for readable.
  - The repair: nothing is opened. A second credential (`tmpfiles.extra`, which the base's own tests use on this image) copies the files to `/run` at each start, before the setup. The drop-in still changes `ExecStart` only.
  - With it: a part that gets no key ends there and says so, and the operation's `package.json` goes along.
  - The faults' machine counted for nothing, as arranged ("inconclusive" without a green G30). It runs again with the next push.
- 2026-12-27T15:53Z The repair is pushed: `baa28aeb6` on `base/t1817-g30`, base run 52133278691, with the words integrity:setup.
  - G30's host side was run without a machine first (files, modes, credentials), and `guest.py` on the played computer: its four parts and its three faults are as wanted. The copy by tmpfiles itself is seen only on the image.
- 2026-12-27T16:45Z G30's second run (base run 52133278691, `baa28aeb6`) ran the operation against the real service: 52 of 53 checks are green, and the red one was a wrong check.
  - Seen on the image: the key after about 3 s, a new one after the program's death and after the power cut, the person signed in 2.8 s after confirming, and the shown key opens the folder later. No secret in the journal, the setup's folders or a dump.
  - The wrong check: with the account's record written, it wanted the operation to say that it is over. The service ends the setup itself as soon as it is back (1.2 s after its end), before the program has asked. The sign-in screen came, with the account there.
  - Now that case wants the sign-in screen, the account, and nothing else said before it; seen red with a fault on the played computer. The operation's own way to its end after the record is shown by our suite only.
  - Times: G30 160 s (60 of them the wrong check's wait), the faults' machine 152 s. Its three faults were seen red, which counts only with a green G30.
  - The third run is 52139747944 at `178e408d8`.
- 2026-12-27T17:25Z G30 is green: base run 52139747944 at `178e408d8`, 54 of 54 checks on three machines, in 113 s.
  - In the same run the faults' machine put three faults into the operation, and each turned its check red.
  - The operation that ships on main was tried against the real service, under the setup unit's own user and locks: to the key, over the program's death and a power cut, to the signed-in person, and with the service killed in confirm (before and after the record) and in the sign-in. No secret in the journal, the setup's folders or a dump.
  - The branch to land is `base/t1817-g30` at `b923039f8`: the faults' machine is out again. That last commit had no run of its own.
  - Not shown on the image: the operation's own way to its end after the record, since the service ends the setup first. Our suite has it.
  - It is with the base's coordinator for their reading.
- 2026-12-27T17:25Z blocked: the base's coordinator reads G30 (base/t1817-g30 at b923039f8), then it goes into a joint branch
- 2026-12-27T17:26Z G30 read by the base's coordinator and accepted (b923039f8): the setup's own operation makes the first account against the real service, over a power cut and the service's end. It lands with the base's fourteenth joint branch.
- 2026-12-27T17:26Z The base's coordinator has read G30 and takes it as it is: `b923039f8` goes into their fourteenth joint branch, whose full run covers it. The branch is left alone from here on.
  - After the record, the service's own way out is what counts there.
  - A change of the operation or of the trial alone starts no base run, and that stays so, since it would build whole images. Whoever changes one of them starts G30 by hand on an image that main has finished, about 20 minutes on one runner:
  - `gh workflow run integrity.yml --ref <branch> -f run-id=<main's last green base run> -f kernel=rouge -f only=G30`
  - The test's code comes from the branch, the image from that run. Read from the workflow's inputs, not tried yet.
- 2026-12-27T17:26Z blocked: G30 lands with the base's fourteenth joint branch (b923039f8)
- 2026-12-27T20:51Z done

## Result

On `main` with the base's fourteenth version (8cfe21dde), whose check G30 creates a first account with the real service on the built system and signs it in. The operation ends by itself also when the answer is lost, and nothing is sent twice.
