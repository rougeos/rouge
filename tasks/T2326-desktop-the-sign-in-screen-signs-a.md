---
id: T2326
title: Desktop: the sign-in screen signs a person in
status: done
owner: t2315-between-people
area: kit
created: 2026-12-28
updated: 2026-12-28T21:32Z
parent: T1276
priority: high
---

## Goal

The computer starts to our sign-in screen, and a person signs in there with their password.

The base's half is on main since 2026-12-26 (T1306): the sign-in screen's own user and unit, and a socket that lists the accounts and signs a person in. Our compositor runs there, and knows that it is the sign-in screen. But nothing of ours asks for the list or for a sign-in, so today it is an image's test that does it.

This is step 8 of the [lock page](desktop/compositor/docs/proposals/lock-and-sign-in.md), "Ours: the plain form". It had no task of its own.

- The person is chosen, and the password is typed into the compositor and goes nowhere else.
- Each end has its words: wrong, a wait, no room in memory, a desktop that did not start.
- It also works while no lock program runs: then the compositor's own plain screen does it.
- The approved look comes with the lock program (T2218), the moves between the two screens with T2220.

## Done when

- [x] Against a stand-in for the service: a person is chosen and signs in; wrong, too early, busy, no room, a desktop that did not start and a lost connection each end in words; a try that is given up is taken back; each seen red once
- [x] The password is in no log, no inspect output, no program's memory but the compositor's, and is wiped after each try
- [x] With no lock program somebody can still choose a person and sign in
- [x] Both outside readers have read it before it lands
- [x] On an image: the computer starts to it, a person signs in, signs out and signs in again

## Log

- 2026-12-28T07:54Z priority: high
- 2026-12-28T07:55Z started
- 2026-12-28T07:55Z Read: the base's half (os/accounts/src/greet.rs), the lock's program, the lock page's step 8. The plan is with the coordinator, in five pieces that land alone. No code yet.
  - In a sign-in screen today the compositor asks for the lock's password check, which the service refuses there every time. That goes with the second piece.
- 2026-12-28T07:55Z blocked: The plan waits for the kit coordinator's yes, and one choice in it: the sign-in name on the plain screen, drawn by us, or the full name as a picture from the service.
- 2026-12-28T07:58Z unblocked
- 2026-12-28T07:58Z The plan is accepted (#15173), and the first piece begins: the connection to the account service goes out of check.rs into a file that the sign-in screen's two will use as well. Nothing changes in what it does.
  - On the plain screen the sign-in name is drawn by us, in small letters. The full name comes with the lock's program.
- 2026-12-28T08:00Z First piece written, f5ed18386 on kit/t2326-sign-in: how a connection to the account service is kept is a file of its own (accounts_line.rs), and password.rs is told the request's line.
  - Two hosted jobs run: gh-52252600326 builds it, with the unit tests, clippy and the lock's steps; gh-52252608771 puts seven faults into the lines that moved.
  - The second piece, the two connections of the sign-in screen, is written meanwhile.
- 2026-12-28T08:09Z Second piece written, 7224ad08c, and main merged (b67013092): greet.rs has the list, who is chosen and the sign-in; the check's stand-in has the service's words for that screen, and the step is test/steps/greeter.py.
  - Two hosted jobs run: gh-52253930860 (build, unit tests, clippy, the new step and the lock's), gh-52253939487 (thirteen faults).
  - Its place on the page changes too: a sign-in screen has a field only where somebody can sign in, and types with the computer's own layout for everyone.
- 2026-12-28T08:14Z First piece, f5ed18386: clean in gh-52252600326 (506 unit tests, clippy, 407 lines of the lock's steps, 0 failed).
  - Of its seven faults, gh-52252608771, six were caught as named beforehand. The seventh, a connection that is not ended when a check is given up, was caught by two other lines than the one named. It runs again with the right line named: gh-52254654894.
  - Third piece written, a98ffa095: the chosen person's sign-in name on the plain screen, with a mark where the arrows choose somebody.
- 2026-12-28T08:17Z Fourth piece written, 08ce60cc3: at the sign-in screen the lock's program is told the people, who is chosen, the step of a sign-in and why the last one came to nothing, and may choose somebody after a press on it.
  - The third piece's commit a98ffa095 does not build: an edit cut a line of greet.rs in two. 352985295 puts it back.
  - Two jobs run on 08ce60cc3: clean, and five faults.
- 2026-12-28T08:19Z Second piece, clean job gh-52253930860 on b67013092: 514 unit tests passed, the new step 55 lines and the lock's steps 393 lines with 0 failed. The job is red all the same: clippy found an import that nothing uses. 16583d8b2 takes it out, on kit/t2326-first-two, a branch with the first two pieces alone for the outside readers.
  - Fifth piece written, 284b0ff53: a greeter starts the lock's program and no other piece, and has no Wayland socket.
  - Running: gh-52255458878 (the first two, clean), gh-52255467876 and gh-52255476616 (all five, clean and seven faults), and the second piece's faults, gh-52253939487.
- 2026-12-28T08:21Z The first piece's seventh fault, a given-up check whose connection is not ended: caught three times out of three by the line named beforehand, gh-52254654894. So all seven faults of f5ed18386 are seen red.
  - The second piece's faults still run.
- 2026-12-28T08:29Z Second piece, faults, gh-52253939487 on b67013092: four faults in the unit tests and eight of nine in the step were caught as named beforehand.
  - The ninth was not: a choice that keeps what was typed left everything green, as the next list emptied the field too. The step now has an arrow with no list in between, 6be4dd94b. It runs three times in gh-52257036893.
  - Third and fourth piece, on 08ce60cc3: 519 unit tests, the step 73 lines and the lock's steps 393 lines with 0 failed, gh-52255140369 (red only for the import that 16583d8b2 has taken out). All five faults caught as named, gh-52255154758.
- 2026-12-28T08:30Z The first two pieces (the connection in a file of its own, and the list, the choice and the sign-in) pass alone in gh-52255458878: 514 unit tests, clippy, the sign-in's step and the lock's, 0 failed. Both outside readers have them now.
- 2026-12-28T08:31Z The first two pieces are clean on 16583d8b2, gh-52255458878: 514 unit tests, clippy both ways, 55 and 393 lines, 0 failed. Both outside readers have them now, at 6be4dd94b, started by the coordinator. The five source files of those two stay as they are until the coordinator has judged what comes back.
  - All five pieces are clean on 996853f4a, gh-52255467876: 519 unit tests, clippy both ways, 75 and 393 lines, 0 failed. Their faults still run, gh-52255476616.
- 2026-12-28T08:35Z All five pieces are written, and every fault put into them has been seen red.
  - The one that was missed is caught three times of three now, gh-52257036893 on 6be4dd94b. The seven of the third to fifth piece are caught as named, gh-52255476616 on 996853f4a.
  - Head of all five: f17e19f14 on kit/t2326-sign-in. Not checked: x86_64, a real account service, an image, and a greeter under a service manager.
  - Waiting for: what the two outside readers say of the first two, as the coordinator has judged it, and T2313 on main.
- 2026-12-28T08:48Z The readings' list is worked into the first two pieces, 67eb1d2cc on kit/t2326-first-two. Four jobs run on it: clean, and all faults of the first two again with the new ones.
- 2026-12-28T08:50Z All five pieces have the repaired first two now, 7d52714ea, and one thing more, b2264894c: Escape on an empty field goes back to whom the sign-in screen began with, as the approved look has it. Its clean job is gh-52260263188.
- 2026-12-28T09:10Z Main with T2313 is merged into both branches: the first two pieces are d80daa556 on kit/t2326-first-two, all five e005e5a64 on kit/t2326-sign-in.
  - Every fault of the first two, old and new, is caught as named beforehand on 67eb1d2cc: gh-52259994605, gh-52259959127, gh-52259967741.
  - Running: clean on both merged heads, with main's new step for the login service (gh-52263259692, gh-52263269238), and the faults of the third to fifth piece again with the two for Escape (gh-52263279236, gh-52263289217).
- 2026-12-28T09:23Z The first two pieces are ready for the whole desktop run: fbc13ac44 on kit/t2326-first-two, main with T2313 merged.
  - Clean on d80daa556, gh-52263259692: 516 unit tests, clippy both ways, the sign-in's step 67 lines and the lock's steps 425, 0 failed. fbc13ac44 adds only the step's measured time.
  - All five are clean on e005e5a64, gh-52263269238: 522 unit tests, clippy both ways, 89 and 425 lines, 0 failed. The nine faults in the step are caught as named, gh-52263279236 and gh-52263289217.
  - One of four faults in the unit tests was not caught: Escape that chooses somebody where nobody is chosen. The test has that case now, a0097f481; gh-52265355860 judges it.
- 2026-12-28T09:28Z The fault that was missed is caught now: all four in the unit tests are red as named on a0097f481, gh-52265355860, and the clean round before them has 522 unit tests and clippy green.
  - Every fault of all five pieces has been seen red. Heads: fbc13ac44 for the first two, a0097f481 for all five.
  - Waiting for: the whole desktop run of the first two on both processor types, and the coordinator's landing.
- 2026-12-28T09:55Z The first two pieces have their whole desktop run on both processor types, 52269885338, started by the coordinator. All five pieces are accepted as built; their own whole run follows when that one has ended.
  - What a long list means for the lock's program is in lock-line.md, ff7c0586b on kit/t2326-sign-in.
- 2026-12-28T10:09Z The whole desktop run of the first two (52269885338) ended green on both processor types. That of all five pieces (kit/t2326-sign-in, ff7c0586b) is started.
- 2026-12-28T10:22Z The whole desktop run of all five pieces ended green on both processor types: 52272302306, kit/t2326-sign-in, ff7c0586b, all 24 jobs.
- 2026-12-28T12:02Z All five parts are written and checked; nothing runs. The first two, (a) and (b), are with the coordinator for landing (kit/t2326-first-two).
  - Parts (c) to (e) go to the outside readers together with T2315's pieces 2 to 4, on kit/t2315-request (a58acd77e). Its whole desktop run is green on both processor types: 52281523405, on 59b552fd6; only a file of the checks has changed since.
  - Left: the outside readings, the landing, and the check on an image.
- 2026-12-28T12:02Z checked: Against a stand-in for the service: a person is chosen and signs in; wrong, too early, busy, no room, a desktop that did not start and a lost connection each end in words; a try that is given up is taken back; each seen red once
- 2026-12-28T12:02Z checked: With no lock program somebody can still choose a person and sign in
- 2026-12-28T12:02Z Two items of "Done when" are checked: the sign-in against a stand-in with all its ends (gh-52285099467; every fault seen red by gh-52265355860), and the sign-in with no lock program.
  - The password's item stays open for one part. Checked are the log at its loudest, the control socket and the compositor's own memory while a try runs. Not measured is the memory of the program that draws the sign-in screen: it is told how many characters are typed, never which.
  - That check comes into the step with the next change to it, so that the outside readers' head does not move for it.
- 2026-12-28T12:12Z Its first two parts are on main (4ae1edd36's text, now in 4c377e2b6). Parts (c) to (e): both outside readings received and judged.
- 2026-12-28T12:47Z checked: The password is in no log, no inspect output, no program's memory but the compositor's, and is wiped after each try
- 2026-12-28T12:47Z The password's item is checked: the memory of the program that draws the sign-in screen has nothing of what is typed, as it is typed or later (gh-52294611135; the same search finds it in the compositor's meanwhile). That line has not been seen red.
  - Parts (c) to (e) are in kit/t2315-between-people = 575697b55. Left: to land, and the image.
- 2026-12-28T12:48Z The first two parts are on main since 4c377e2b6: choosing a person and signing in at the sign-in screen. Left: parts (c) to (e) with T2315 (kit/t2315-between-people), and a trial on an image with the real account service.
- 2026-12-28T12:50Z For the base system: this comes with the nineteenth joint image, in specs/os-plan.md (the unit of the sign-in screen, the test image's default, G20 with real keys).
- 2026-12-28T13:41Z Parts (c) to (e) are ready to be taken, in kit/t2315-between-people, c2564c917. Whole desktop run 52304557152 is green on both processor types, 0 failed.
  - Left: the landing, and the trial on an image: the computer starts to the sign-in screen, a person signs in with real keys, signs out and signs in again.
- 2026-12-28T14:01Z checked: Both outside readers have read it before it lands
- 2026-12-28T14:01Z checked: Both outside readers have read it before it lands
- 2026-12-28T14:25Z Parts (c) to (e) are on main with the 61st build (093ecc9b6). The compositor that main holds at 26caf9275 is the one of the whole desktop run 52310004710: 24 jobs green, 0 failed on both processor types.
  - Left is the trial on an image: the computer starts to the sign-in screen, a person signs in with real keys, signs out and signs in again.
- 2026-12-28T14:25Z blocked: The trial needs an image where the sign-in screen's unit starts without --no-shell-folders and the test image shows our sign-in screen. That is the base's part of the nineteenth joint image (specs/os-plan.md), with the check G20.
- 2026-12-28T19:13Z checked: On an image: the computer starts to it, a person signs in, signs out and signs in again
- 2026-12-28T19:13Z On main with the twentieth joint branch (c679471ad, run 52346729081): the test image starts to our own sign-in screen, and G20 signs two people in with the machine's keyboard, a wrong password first. Left: the look with the people in it (T2398).
- 2026-12-28T20:58Z On the test PC: one person and two, chosen by the arrow keys, signed in with real keys; the desktop is there 1.8 s after Return. A fault found on the way: T2472.
- 2026-12-28T21:32Z done

## Result

A person chooses their name at our own sign-in screen and signs in: on main, in the image, and tried on the test PC with one person and with two, with real keys. The desktop is there 1.8 s after Return. One fault found there goes on as T2472.
