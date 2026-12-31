---
id: T2314
title: Several people: a desktop behind costs nothing
status: done
owner: t2315-between-people
area: kit
created: 2026-12-28
updated: 2026-12-28T21:06Z
parent: T1939
---

## Goal

Piece 2 of [several-people.md](desktop/compositor/docs/proposals/several-people.md), section 13 and section 6.

When somebody else is in front, the desktop behind draws nothing. Its apps are told that nobody sees them, and get one word a second, as windows on another desktop do (T629). The desktop's own program is told too, and the computer counts it as nobody being there, at once.

## Done when

- [x] Ten test apps behind: no picture; one timer of our own a second, which tells all of them at once, and none once all have stopped asking (what an app says in answer wakes the compositor too, and is the app's); a program with one thread goes on; each seen red once
- [x] On main, and the base's coordinator told

## Log

- 2026-12-28T16:52Z assigned: t2315-between-people
- 2026-12-28T16:52Z Kit coordinator: given to t2315-between-people, to begin while the build machines test T2316. Without a design question: section 6 of several-people.md decides it.
- 2026-12-28T16:54Z started
- 2026-12-28T16:54Z t2315-between-people: Plan, from reading main's code before the 64th build lands. Section 6 of several-people.md holds; one row of its table is met already (the desktop's own program).
  - Where "behind" is known: in one place, the lock's `is_in_front` (lock.rs). It goes with the pause of the card and comes back before the first frame is made, and the checks can play it without a second session (`test_lock` away and front). One question `is_behind()` on it, asked by everything below.
  - The rows of the table:
  - 1. Pictures: a pass asked for behind is not begun, and none is queued. Its return draws it. (Today the real backend returns without a word to anybody; the one without a screen goes on drawing.)
  - 2. The word to draw the next picture: one timer for the whole session, at most once a second, that answers every surface together (windows of all desktops, the desktop's pieces, the lock program, the pointer's picture). It is set by a surface that asks, so with none asking nothing wakes. Today a covered window has a time of its own, so ten apps could wake it ten times a second.
  - 3. `suspended`: a window is told by one rule, "on the desktop in sight, and we are in front", at the leaving, at the return, and for a window that comes while we are behind.
  - 4. The desktop's own program is told already: the line to it says `locked` (T1781), and a session behind always is. It gets the same one word a second. No new word.
  - 5. The processor's fast clock: unchanged (0.3 s after the last picture).
  - 6. "Nobody is there": said as we leave the front, whatever keeps the screen on, and by a session that starts behind. Taken back at the return, and its time counts from then.
  - The return: `suspended` goes before the first frame, which is a whole one.
  - The check (a step of its own): ten test apps behind, some drawing all the time, one with one thread that waits for the word. No picture; at most one wake-up a second, and none once all have stopped; the return's first frame is whole, no window keeps `suspended`, and how long it took. Each line is to be seen red once.
  - Measured on a hosted machine, main against this branch: pictures, our wake-ups and the kernel's count of them over a minute, and the first picture after the return.
- 2026-12-28T16:59Z t2315-between-people: Written: src/unseen.rs and its few calls, and the step session_behind (branch kit/t2314-behind, fd5aa83bc, before the 64th build is on main; main is merged once it is).
  - The first hosted job runs: unit tests, clippy both ways, the new step, and the steps of the lock, the sleep, the desktops and the login service (gh-52342452611, arm64).
  - Without a screen `test_lock` plays the change. What a real card does with two real sessions is measured next, with the virtual card of test/shown-check.py.
- 2026-12-28T17:13Z t2315-between-people: Measured on a virtual card with two real sessions of the login service (run 52342630370, arm64, branch kit/t2314-measure, twice each, ten apps of which six draw at every word they get). The first session is behind for 60 s:
  - main: the apps that draw get no word at all, 0 in 60 s, so a program with one thread stands still. The kernel woke the compositor 25 times, under 10 ms of the processor. The login service was not told that nobody is there.
  - this branch: each app gets 60 words in 60 s. The kernel woke the compositor 129 and 133 times, about two a second: our one timer, and one turn for all the apps' answers. 30 ms of the processor. The login service is told, also by a session that starts behind.
  - Back in front, the first picture is on the screen 25 and 26 ms after the order on main, 25 and 25 ms here.
  - In front both compositors are woken about 1000 times a second and take 270 to 300 ms of the processor a second.
  - One line was red on both: with no app asking, 4 wake-ups in 10 s. They come from looking for the account service every five seconds, which that machine has not. The check now has one that answers, and is run again.
- 2026-12-28T17:23Z t2315-between-people: main with the 64th build is merged in; the head is 535b24907.
  - The first job (gh-52342452611, arm64) had two red lines.
  - One is the check's own: the table of the lock looked at a picture made behind, and none is made there now. It looks at the first picture after the return.
  - The other needs a device that a hosted job has not (the held pictures); that step stays with the workflow.
  - Running now, all on this head: the clean round, and the twelve faults in two jobs (gh-52346805790, gh-52346818321, gh-52346831264).
- 2026-12-28T17:24Z t2315-between-people: measured again with two real sessions on a virtual card, ten apps, 60 s behind, twice each (run 52345099525, x86_64).
  - Main: the apps that draw get no word at all behind, so a program with one thread stands still. The compositor is woken once; the login service is told nothing.
  - Ours: one word a second for each (60 of 60), 98 and 105 wake-ups of the compositor in the minute, 10 ms of the processor. The login service hears at once that nobody is there.
  - Once no app asks any more: 0 wake-ups in 10 s, on both. The 4 that the first run saw came from the check, which had no account service; it has a stand-in now.
  - The first picture after the return: 23 ms after the order with ten apps, the same as main.
  - The check with two sessions: ours 27 of 27 lines, twice; main has the 3 red lines that this task is about.
- 2026-12-28T17:27Z reworded item 1 of 'Done when'; it was: Ten test apps behind: no picture, at most one wake-up a second, and none once all have stopped asking; a program with one thread goes on; each seen red once
- 2026-12-28T17:27Z t2315-between-people: the first item is worded anew at the kit coordinator's word (#16639): the rule is our one timer, and the apps' answers are theirs.
  - Measured with six apps that draw all the time: 60 wake-ups by our timer in the minute, about 100 in all.
- 2026-12-28T17:43Z t2315-between-people: the clean round on 535b24907 is green (gh-52346805790, arm64): 564 unit tests, clippy both ways, the new step 15 lines, the steps between people and of the sign-in screen 217, the lock's 351, those near it 408; 0 failed, 0 unjudged.
  - Put back, all twelve faults turned the line red that is meant for them (gh-52346818321, gh-52346831264), each round to its end.
  - One of the twelve (nobody tells the apps) was expected to turn a second line red too, and did not: with no word given, there is none to take back. The expectation was wrong, not the check.
  - Started: the whole desktop run on both processor types, on cc0e52d2d.
- 2026-12-28T18:02Z t2315-between-people: the whole desktop run on cc0e52d2d is green on both processor types (52350342990). It is read by its lines, as the jobs' color said nothing at that time.
  - All 16 parts end with 0 failed: 9,929 lines and 564 unit tests on each processor type, and the check with two real sessions 27 of 27.
  - The new step takes 23.0 s on both. Final head: cc0e52d2d. Left: landing it, and telling the base's coordinator.
- 2026-12-28T18:02Z checked: Ten test apps behind: no picture; one timer of our own a second, which tells all of them at once, and none once all have stopped asking (what an app says in answer wakes the compositor too, and is the app's); a program with one thread goes on; each seen red once
- 2026-12-28T18:11Z t2315-between-people: in the joint tree two lines of the kit's own part `lock` were red (kit run 52350925739). I had run the compositor's check on this change, and not the kit's parts on its compositor.
  - It is the check and not the product: it read a picture made behind, and none is made there now. By reading, no first frame on a card shows a time, a message or a letter from before.
  - The check now stops the program before the return and looks at the first frame: the picture at rest, or the cover where the program did not come to rest. No frame may be made meanwhile.
  - On kit/t2314-lock-return ba8b80425, on top of the joint 65th. Running: the clean round (gh-52355147608), five faults (gh-52355163875), the compositor's steps (gh-52355182594).
- 2026-12-28T18:43Z t2315-between-people: the kit's part `lock` is repaired, ba8b80425 on kit/t2314-lock-return; the check alone, the compositor stands.
  - Clean (gh-52356490102, arm64): lock 19, sign-in 32, between 11, 0 failed, 0 unjudged. The compositor's steps (gh-52355182594): 340 lines, 0 failed.
  - Five of five faults turned their line red (gh-52356499749): an old picture kept, letters kept, a frame made behind, the time kept at rest, the wait kept at rest.
  - Two jobs before these judged nothing, as the joint tree's native module was not built yet.
- 2026-12-28T19:19Z In the 65th's joint tree (kit/joint-65), on main with that build, about 22:30Z. The compositor's run of that tree is green on both processors.
- 2026-12-28T19:56Z On main with the 65th build (3d698d72c). A session behind another costs next to nothing: it draws nothing and wakes for nothing. The base is told.
- 2026-12-28T19:56Z checked: On main, and the base's coordinator told
- 2026-12-28T19:56Z t2315-between-people: On main with the 65th build of Kit (c2fc329ab, in 3d698d72c). The base's coordinator is told what the login service now hears and what a session behind costs (#17045). Nothing is left here; seen on virtual cards only, not on a real machine yet.
- 2026-12-28T21:06Z done

## Result

On main with the desktop's 65th build (c2fc329ab, in 3d698d72c). A session behind another one draws nothing and wakes for nothing of its own; ten test apps behind have one timer a second between them, and none once they have stopped asking. Seen on virtual cards only, not on a real machine yet.
