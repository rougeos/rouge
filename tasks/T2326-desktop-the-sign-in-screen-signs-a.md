---
id: T2326
title: Desktop: the sign-in screen signs a person in
status: in-progress
owner: t2315-between-people
area: kit
created: 2026-12-28
updated: 2026-12-28T08:50Z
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

- [ ] Against a stand-in for the service: a person is chosen and signs in; wrong, too early, busy, no room, a desktop that did not start and a lost connection each end in words; a try that is given up is taken back; each seen red once
- [ ] The password is in no log, no inspect output, no program's memory but the compositor's, and is wiped after each try
- [ ] With no lock program somebody can still choose a person and sign in
- [ ] Both outside readers have read it before it lands
- [ ] On an image: the computer starts to it, a person signs in, signs out and signs in again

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
