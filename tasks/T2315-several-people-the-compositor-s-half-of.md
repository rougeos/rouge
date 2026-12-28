---
id: T2315
title: Several people: the compositor's half of the change from one person to another
status: done
owner: t2315-between-people
area: kit
created: 2026-12-28
updated: 2026-12-28T15:16Z
parent: T1939
---

## Goal

Piece 5 of [several-people.md](desktop/compositor/docs/proposals/several-people.md), section 13 and section 3. It lands before the base's half (piece 4), so that the compositor knows the words when the service first says them.

- It asks for somebody else only after a press of the person.
- It learns the three words of the account service, and takes no key on a screen that nobody picked.
- The covers have a way to another person, also when no lock program runs.
- The lock key does what section 3 says, with every layout and over a full screen window.

## Done when

- [x] Against a stand-in for the service: no press, no request; a late right opens nothing; the word open counts once, behind, and not after a lock or a sleep; with no lock program somebody else signs in; a full screen window is gone after the lock key; each seen red once
- [x] Both outside readers have read it before it lands, with the base's pieces if they are ready together
- [ ] On main, with the sentences of the lock page that change

## Log

- 2026-12-28T07:42Z assigned: t2315-between-people
- 2026-12-28T07:42Z started
- 2026-12-28T07:48Z Plan sent to kit-coordinator. First the page with the lines between the compositor and the account service, then code after their word.
  - Found on the way: today's compositor passes over a field that it does not know in the service's 'ready' (read in the parser's source), so a new service can say there that it knows more, and an image with only one new half changes nothing.
- 2026-12-28T07:51Z The page with the lines is written: branch kit/t2315-between-people, 050624333, desktop/compositor/docs/proposals/between-people-line.md. No code.
  - One connection stays one; the service's three words come at any moment; neither side says a new line before the other has said that it knows them.
  - Read against both sides' source and every example parsed; nothing was run.
  - Waiting for the coordinator's reading, then the base's.
- 2026-12-28T07:51Z blocked: The page with the lines (050624333) waits for the kit coordinator's reading and then the base's. No code before that word.
- 2026-12-28T07:54Z The page is accepted by the coordinator and goes to the base. Its three small remarks are in (who is brought back, a name's length, what counts with no number). The code waits: the sign-in screen's own requests come first (T2326).
- 2026-12-28T08:11Z The base has agreed to the page with five changes, and they are in it: 18f9108af. A sleep ends a change for everyone; every greeter is told get_ready on its first word; the compositor says people as soon as it can; a check goes out in one write; and three limits.
  - One gap is with the coordinator: what a greeter does that is never told get_ready.
- 2026-12-28T09:55Z unblocked: The coordinator has given the word for the code: on top of the sign-in screen's branch, against a stand-in for the account service.
- 2026-12-28T09:55Z Plan for the code sent. The pieces, in order:
  - the lock key where the password cannot be checked; the line with its numbers; what a session behind and in front says and hears; the request; the covers' way to another person.
  - Open: the base's changed words for its first part, and what tells the compositor that somebody else may be offered.
- 2026-12-28T10:09Z Pieces 2 and 3 are written on kit/t2315-between-people (6cd607122): the service's words, their numbers and answers, the new picture behind another session. Their first job runs (gh-52272819878).
  - The lock key's step was at fault and not the code: its window did not draw as large as it was told. Repaired (bf324dff6), and its job runs again with both faults (gh-52272810773).
- 2026-12-28T10:22Z Piece 1, the lock key where the password cannot be checked, is ready to land alone: kit/t2315-lock-key, 256d80f86. gh-52272810773: 506 unit tests, clippy both ways, 15 + 348 lines, 0 failed; both faults caught as named. Its whole desktop run is not started.
  - Pieces 2 and 3 are green in their first job (gh-52272819878, arm64): 531 unit tests, clippy both ways, 40 lines of their own, 89 of the sign-in screen, 305 of the lock. Their faults are not run yet.
  - Pieces 4 and 5 (the request, the cover's sign) are written too; a9216e4e5 has all five, in gh-52274887754 with pictures of the sign.
- 2026-12-28T10:45Z Piece 1's whole desktop run is green: 52274994682, kit/t2315-lock-key, 256d80f86, all 24 jobs on both processor types.
  - The first job of all five pieces (gh-52274887754, a9216e4e5) is red in two lines. One is the step's own fault (it looks while the cover still comes), one is the code's: the sign-in screen does not look at its field again when the service says that it can bring others forward. Both are being repaired.
- 2026-12-28T10:47Z Both red lines of gh-52274887754 are repaired, and three more faults found by reading the code again, each with a check. The branches:
  - kit/t2315-request (b6c540703) has pieces (c) to (e) of T2326 and pieces 2 to 4, for the outside readers. kit/t2315-between-people (9691a66ee) has the lock key, the cover's sign and the lock page's sentences on top.
  - Their clean jobs run (gh-52278804422, gh-52278907669), and the faults of all pieces in four more. The pictures of the cover's sign are with the coordinator.
- 2026-12-28T10:49Z The cover's sign, by the coordinator's ruling: alone and centered, 24 points under the field, and in the same place where there is no field; during a change the clock stands in the field's place and the sign is gone. Written (bf3e122a6), its job with new pictures and its five faults runs: gh-52279190021.
- 2026-12-28T11:03Z kit/t2315-request is ready for the outside readers: 59b552fd6, pieces (c) to (e) of T2326 and pieces 2 to 4. Its clean job is green (gh-52278804422, on b6c540703; only the step's file has changed since). Its faults still run and its whole desktop run is not started.
  - Two races of the step itself are repaired: it went on before a session's first frame, and it looked for the pointer once. The cover's sign runs again with that (gh-52281427496).
- 2026-12-28T11:04Z The whole desktop run of kit/t2315-request (59b552fd6) is started on both processor types.
- 2026-12-28T11:09Z One fault was not caught (`takes`, gh-52278919583): the step's Return came after the service's word had been read, so the moment it is about was never run.
  - The step is repaired (43be4d33b on kit/t2315-request) and runs with the clean code and with the fault: gh-52282359344. The whole desktop run is 52281523405.
- 2026-12-28T11:16Z The cover's sign is green (gh-52281427496, c325ff912): 534 unit tests, clippy both ways, 72 lines of the step; each of its five faults had its named red line. Its pictures are the same as before.
  - The faults of pieces 2 and 3 (gh-52278816653): all 15 caught as named. In gh-52278828155 six were caught; `endless` and `deaf` stopped the step before its last line, which is repaired (13d188a25) and runs again: gh-52283614409.
- 2026-12-28T11:18Z `takes` is caught (gh-52282359344): its named line is red with the fault, and green three times with the clean code. kit/t2315-request (a58acd77e) is ready for the outside readers; nothing under src has changed since 59b552fd6.
  - Of the 40 faults of pieces 2 to 4, 32 had their named red line in a round that ended by itself. In the other eight the step stopped before its last line. That is repaired in the step, and they run again: gh-52283614409 and gh-52283866272.
- 2026-12-28T11:22Z The whole desktop run of kit/t2315-request is green on both processor types: 52281523405, 24 jobs, on 59b552fd6. It is the first run of pieces 2 to 4 on x86_64: the step between_people had 63 lines there and on arm64, 0 failed.
  - Since then only the step's own file has changed (a58acd77e).
- 2026-12-28T11:25Z `endless` and `deaf` are caught as named, each round to its last line (gh-52283614409). Six faults are left, in gh-52283866272.
  - kit/t2315-between-people (fe44d42a3) has the repaired step merged in; its clean job is gh-52285099467.
- 2026-12-28T11:35Z All 40 faults of pieces 2 to 4 have had their named red line, each in a round that ended by itself. The last six are in gh-52283866272, where the clean step was green twice too (a58acd77e).
  - Left to read: the clean job of kit/t2315-between-people (gh-52285099467); then its whole desktop run.
- 2026-12-28T11:40Z The clean job of kit/t2315-between-people is green (gh-52285099467, fe44d42a3, all five pieces): 534 unit tests, clippy both ways, 72 lines of the step, 89 of the sign-in screen, 366 of the lock, 0 failed.
  - Its whole desktop run on both processor types is started: 52287158393.
- 2026-12-28T11:55Z The whole desktop run of kit/t2315-between-people (fe44d42a3, all five pieces) is green on both processor types: 52287158393, 24 jobs. The step had 72 lines on each, the lock key's 8 on each, none red.
  - Left: the outside readings of kit/t2315-request (a58acd77e), the base's changed words and its `others`, the landing, and a check on an image.
- 2026-12-28T12:02Z checked: Against a stand-in for the service: no press, no request; a late right opens nothing; the word open counts once, behind, and not after a lock or a sleep; with no lock program somebody else signs in; a full screen window is gone after the lock key; each seen red once
- 2026-12-28T12:12Z Pieces 2 to 4 (with the rest of T2326): both outside readings received and judged. The agent has the list.
- 2026-12-28T12:12Z Both readings received and judged. The repairs come on kit/t2315-request, then on kit/t2315-between-people. The first two parts of T2326 are on main, which is merged into both first.
- 2026-12-28T12:26Z Both readings received and judged. The repairs are written on kit/t2315-request (0ec7b4e7c, with main merged): first hosted job gh-52294611135 compiles them and runs the steps; then the job with each new check seen red.
- 2026-12-28T12:38Z The repairs are green on kit/t2315-request (gh-52294611135: 534 unit tests, clippy both ways, 83 + 90 + 358 lines). Merged into kit/t2315-between-people = 575697b55, pushed. Running on that head: a clean job and three jobs that put 30 faults back; then one whole desktop run.
- 2026-12-28T12:47Z Handed over at the coordinator's restart. Branch kit/t2315-between-people = 575697b55, pushed, with the repairs after both readings; nothing uncommitted.
  - Four hosted jobs on that head still run and are not read: gh-52296659702 (clean), gh-52296671808, gh-52296684398, gh-52296696510 (30 faults put back).
  - Left: read them, repair what they show, one whole desktop run on both processor types, then landing.
- 2026-12-28T12:55Z started
- 2026-12-28T12:56Z The clean job of the repaired head is green: gh-52296659702, 575697b55, arm64: 535 unit tests, clippy both ways, 92 lines of the step, 90 of the sign-in screen, 366 of the lock, 0 failed. The cover's pictures are as ruled.
  - The step takes 83.6 s there; that goes into its file. The three jobs with faults put back still run.
- 2026-12-28T13:07Z The three jobs with faults put back are read (575697b55): 27 of 30 were caught, 25 of them in a round that ended by itself.
  - Not caught: `relock`, `old_menu` and `old_sign`. Each time the step looked where another line of the code does the same: after an `open`, with a program not at rest, once the next connection was there.
  - `who` and `no_cover` had red lines, but the step broke off before its end.
  - Repaired in the step alone, bc5d008ff; nothing under src has changed. Three jobs run on it, each with the clean step first: gh-52301421462, gh-52301434127, gh-52301446126.
- 2026-12-28T13:18Z The three faults that the step had missed are caught now, each by its named line (bc5d008ff, arm64): `relock` (gh-52301421462), `old_menu` (gh-52301434127), `old_sign` (gh-52301446126). The clean step was green in all three, 93 lines.
  - `who` and `no_cover` had their named lines red, but the step broke off again, one line further on: there the program had been ended, and the step read a field of a state that is not there. Repaired in the step, c2564c917.
  - Those two run once more, each with the clean step first: gh-52303226940 and gh-52303239894. Then the whole desktop run.
- 2026-12-28T13:26Z Every fault of the repairs has had its named red line, each in a round that ended by itself: the last two are gh-52303226940 and gh-52303239894, on c2564c917, where the clean step was green twice, 93 lines.
  - The whole desktop run of kit/t2315-between-people (c2564c917) is started on both processor types.
- 2026-12-28T13:31Z The lock key's piece is on main with the 58th build (658bf0896): where nothing can be locked, the key leads to the desktop.
  - The rest is on kit/t2315-between-people, its whole run under way.
- 2026-12-28T13:41Z Ready to be taken: kit/t2315-between-people, c2564c917. Its whole desktop run is green on both processor types: 52304557152, 24 jobs, 8916 lines and 535 unit tests on each, 0 failed. The step has 93 lines there, the lock key's 8.
  - All 30 faults of the repairs were caught by a named line. The step's measured time is in its file (84 s; 80 and 85 s in this run).
  - Main at e3f59e01f merges without a conflict; that was tried and not built.
  - Left: the landing, and the trial on an image with the real account service.
- 2026-12-28T13:50Z Taken into the 61st build by the coordinator: c2564c917 is in kit/joint-61a, whose whole run is going. A repair for something red there comes on kit/t2315-between-people.
- 2026-12-28T13:50Z To the entry before: kit/joint-61a holds this piece as one commit of its own, b2da82223, so c2564c917 itself is not in its history.
  - Compared by content with a merge of c2564c917: nothing is lost. One place in main.rs met a change of the 60th build, and both sides are kept there. Read only; the check is that branch's whole run, 52308639815.
- 2026-12-28T14:01Z checked: Both outside readers have read it before it lands, with the base's pieces if they are ready together
- 2026-12-28T14:25Z done
- 2026-12-28T15:16Z The page between-people-line.md has the base's changes, marked (B): af5465d13 on kit/t2315-between-people, that one file. Read against the code of both halves; nothing was run with both.
  - All of them fit what the compositor does but one: a `back` that is heard behind keeps its sign until that session is next in front. To be repaired here.
  - What each half still lacks before both are switched on is with the two coordinators. On this side: the locked screen's program does not read the words of a change yet (T2316), and both real halves have not met on an image.

## Result

On main in the 61st build (093ecc9b6): from one person's screen to another's, the locked screen and the sign-in screen change over without the desktop of either being seen.
The account service does not use the new lines yet; that is the base system's half (T1940).
