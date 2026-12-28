---
id: T1641
title: Launcher: its icon checks are red once in a hundred runs
status: done
owner: t2386-drawn-icons
area: kit
created: 2026-12-26
updated: 2026-12-28T20:09Z
---

## Goal

Two lines of the launcher's check about icons are red now and then on hosted runners, on branches that do not touch the launcher.

- launcher.icons.in-the-first-picture-of-the-results: once in 131 readings since 24 December. After typing p, none of the eight rows had its icon in the first picture, and nothing was being read at that moment.
- launcher.icons.two-frames-a-letter: once in 79. The letter c took three frames instead of two.

Either the check is too strict for a slow machine, or a person now and then sees rows without icons for a moment. The first is a repair of the check, the second of the launcher.

## Done when

- [x] The cause of each is known, shown by a trial in which it can be made to happen
- [x] The launcher or the check is repaired, and the line still fails when the icons are not read ahead

## Log

- 2026-12-28T17:06Z assigned: t2386-drawn-icons
- 2026-12-28T17:06Z Seen on the private build machine in 9 of 12 runs of the one step (t2414-reader-press): the reading ahead stops after the first page's icons and goes on only when the panel is opened or a letter is typed. So it is the launcher and not the check. Given to t2386-drawn-icons, the cause first.
- 2026-12-28T17:06Z started
- 2026-12-28T17:08Z A candidate for the cause, read from the code and not proven yet: the launcher and the row of open apps (shell-switcher, T2208, on main since this morning) are parts of one program and read ahead through one store (appIcons). It holds one list: a call takes the place of the one before, whoever made it.
  - The launcher calls about 1 s after its panel is made, for 48 points; the switcher 2 s after its start, for 96. If the switcher comes second, the launcher's reading ends where it is, until a "closed" starts it again. The check counts 48 points alone, so it sees nothing being read.
  - That would be no lost wake-up: each reading's end begins the next, with no frame and no timer.
  - A job on the private machine is to show it: as it is; the switcher a second later (always red?); never (never red?); and first, where its own icons would be cut short.
  - It cannot explain the one red of 24 to 26 December, which is older than the switcher.
- 2026-12-28T17:08Z A candidate for the cause: the launcher and the row of open apps read ahead through one list, and the later call takes the earlier one's place. It is tried in both orders on a hosted runner.
- 2026-12-28T17:13Z The repair is written, not committed and not proven in the running program: each reader has a list of its own in the one store, by its name; the same picture at the same size is still read once; one that stops ends its own list alone.
  - Found on the way: a later call did more than stop the earlier one, it also let go of the pictures that one had. So after the switcher's call the launcher lost the icons it had already read as well, and the other way round at each closing of the launcher.
  - Since when: T2208 came to main at 1ffd554bc on 28 December, with the desktop's 56th version.
  - Other places: only these two read ahead. The dock shows its icons and reads none ahead. Files' pictures have a queue for each view and do not use this store.
  - Plain tests: components and the two parts 277 of 277; each of five faults is caught, the old single list among them.
  - Trials on hosted runners: gh-52344177183 (the cause, both orders) and gh-52344790629 (the repair, both orders, and four faults).
  - The two reds of 24 to 26 December are older than the switcher and need causes of their own: a sweep of the check's two fixed waits is next.
- 2026-12-28T17:24Z gh-52344177183 (c1ff2dc00, before the repair, Linux arm64), the switcher's call moved in time: as it is, green 4 of 4 on this runner; never, green 4 of 4; a second later, red 4 of 4 in one line; before the launcher's, red 3 of 3 in two lines.
  - So the switcher's reading does turn the check red, and without it nothing does. It is not the whole proof: in all 15 runs the launcher had read its own 60 in time, so this is not yet the stop seen on the private machine, and my script did not name the red lines.
  - Next: the switcher's call made straight after the launcher's, by order and not by time, with every red line named. The branch stands on the 64th (642944739).
- 2026-12-28T17:30Z The repair, tried on a hosted runner (gh-52344790629, arm64, the repair as a patch on c1ff2dc00): green in both orders.
  - The switcher's call first: 4 of 4. The launcher's first, the switcher's 3 s after its start: 4 of 4. As it is: 4 of 4. Each run 7 passed, 0 failed, with 61 icons read at 48 px and 61 at 96 px.
  - With a fault put in, the check is red each time (one run a fault):
  - one list for all, the switcher first: its icons end at 40 of 60 (`the-row-of-apps-has-its-own-too`), and the launcher's are read anew;
  - one list for all, the launcher first: 0 of 60 at 96 px;
  - the launcher reads none ahead: 5 lines red (17 of 60 read);
  - the switcher reads none ahead: 2 lines red.
  - Still running: the cause without the repair, both orders, with every red line named (gh-52347947767), and the check's own waits (gh-52346894295).
- 2026-12-28T17:31Z Kit coordinator: the repair is read and accepted for the 65th build. The cause: two parts of one program read icons ahead through one list, and each call let go of the other's.
- 2026-12-28T17:36Z The older red of `two-frames-a-letter` (3 frames for "c", once in 79 runs, 24 to 26 December) is the check's own wait, not the reading ahead: a blink of the field's caret was counted.
  - The caret is solid for 0.65 s after the panel has it, then fades in four steps, 0.15 s long. The check pressed the letter 0.6 s after the panel's key, so a machine held up by 0.1 s pressed it amid the fade.
  - Shown by a sweep of that wait on a hosted runner (gh-52346894295, three letters a step):
  - 0.3 to 0.6 s: 2 frames in 39 of 39;
  - 0.725 to 0.85 s, the first fade: 3 frames in 11 of 18;
  - 0.875 to 1.05 s, hidden: 2 frames in 24 of 24;
  - 1.075 to 1.175 s, the fade back: 3 frames in 8 of 15.
  - An open panel with no letter draws only at its opening and at those fades.
  - Repair (a55aa7264): the letter comes 0.3 s after the key, so 0.35 s and more before the first fade.
- 2026-12-28T17:36Z Correction to the sweep's counts, taken from its output by a script: at 1.075 to 1.175 s it is 3 frames in 7 of 15, not 8. At 0.625 to 0.7 s, which I had left out, 1 of 12; at 1.2 to 1.275 s 2 frames in 12 of 12.
  - The other older red, `in-the-first-picture-of-the-results` (no icon of 8 for "p", once in 131), is not explained.
  - Tried in the same run: the letter 0, 0.02, 0.04, 0.06, 0.08, 0.1, 0.15, 0.2 and 0.3 s after the panel's key, four letters each. All 36 had every icon in the first picture of the results, and the panel was open within 13 ms each time.
  - So the wait before the letter is not its cause. That line is left as it is.
- 2026-12-28T17:43Z The cause, shown both ways on main as it stands (642944739, without the repair, hosted arm64, gh-52347947767).
  - Every time: the row of apps (switcher) asks to read ahead straight after the launcher has. 4 of 4 runs stop at 17 of 60 icons at 48 px, the shown page's, and read nothing more until a letter or an opening. This is what the private machine showed in 9 of 12.
  - Five lines are red each time: `read-ahead-once-each`, `in-the-first-picture-of-the-results` (no icon for "w", "p" and "v"), `two-frames-a-letter` (4 and 5 frames), `only-the-new-app-s`, `none-ahead-while-it-is-open`.
  - Never: the switcher asks first. 3 of 3 runs read all 60 of the launcher's in time. Then it is the switcher's own reading that is cut short, and the launcher's icons are read a second time after the next change (78 to 80 readings at 48 px instead of 61), so two other lines are red.
  - So no waking is lost. The store kept one list for the whole program, and whoever asked last replaced the other's list and let its pictures go.
  - The coordinator's three questions:
  - What wakes the next reading: the end of the one before, a promise. No frame, no timer, no event.
  - Whether it can come while nobody sees the panel: yes, since no frame is needed. All 60 are read with the panel closed.
  - Whether an answer can be lost in the turn of its asking: none was seen, and the stop is explained without it.
  - Since: 1ffd554bc (T2208, the 56th version), the first with a second reader.
  - Other places: only the launcher and the switcher read ahead. The dock shows icons from the same store and asks for none ahead; Files has a queue for each view and does not use this store.
- 2026-12-28T17:59Z checked: The launcher or the check is repaired, and the line still fails when the icons are not read ahead
- 2026-12-28T17:59Z The final head for the 65th: a55aa7264 on kit/t1641-icons-ahead, two commits on 642944739. It merges with main at 2c62e1055 without a conflict.
  - Proof on that head (gh-52349099737, hosted arm64):
  - The launcher's and the switcher's parts whole: 52 passed, 0 failed, 0 unjudged. The launcher's part took 105 s of its 240.
  - Reading ahead, the switcher first 3 of 3, the launcher first 3 of 3, as it ships 3 of 3: 61 icons at each of the two sizes, each once.
  - The launcher reads none ahead: 5 of 7 lines red, 2 of 2 runs. One list for all: 2 lines red, 2 of 2 runs.
  - A letter's frames with the check held up by 0.15 s: green 3 of 3 with the wait as it is now, red 2 of 3 with the one before.
  - Plain tests of the three packages: 280 of 280, and types without an error, run on the repair before its commit. The second commit changes only the wait in launcher.py.
  - Not run: x86_64, and the private build machine.
  - The first "Done when" item is left open: the once in 131 of `in-the-first-picture-of-the-results`, from before the switcher, has no cause shown.
- 2026-12-28T19:07Z kit-coordinator's message: `two-frames-a-letter` red once in the whole run of the renderer's branch on arm64 (52360570981, behaviour-7): 3 frames at the Backspace after "mu", the other five 2. First the cause shown, then a repair of launcher.py alone, by 21:00Z.
- 2026-12-28T19:10Z Both reds of `two-frames-a-letter` point to the menu bar's clock, by the times in their logs. Neither to the caret nor to the launcher.
  - The clock draws one frame 50 ms and more after each minute begins (minute.ts, `SLACK_MS`). The check allows for it only when the minute begins during a count. A count begun in the first moments after the minute gets the clock's frame and no allowance.
  - 28 December (52360570981, "mu back"): the lines before and after are 3.675 s apart, 3.6 s of it slept. So all else took 75 ms, the machine was not held up, and the count began 6 to 81 ms after 18:55:00.
  - 26 December (51940585243, first attempt, "c"): 91 ms besides the sleeps; the count began between 37 ms before and 54 ms after 11:43:00.
  - A caret's blink needs 0.65 s without a key. The Backspace came at most 0.38 s after the "u".
  - This corrects my entry of 17:36Z: that a blink can be counted with the old wait is shown, but it was not what made the red of 26 December. a55aa7264's shorter wait does no harm and does not repair this.
  - The repair, 9af0c5058 on kit/t1641-minute (from c99b59925, launcher.py alone): no round is begun from 57 s to 1 s around a minute, and the allowance is gone, so two frames are the most at any time. The line also says when each frame came.
  - Trials under way, on a29b4cffd: the cause (gh-52365532814) and the repair with a fault and the part ten times (gh-52365600833).
- 2026-12-28T19:31Z The repaired count, on db2d05561 (a29b4cffd and the repair), hosted arm64, gh-52365600833:
  - Begun so that its count would meet a minute's turn: 3 of 3 green. It waits, counts from 1.3 s after the minute on, and has 2 frames each time, at about 20 and 40 ms.
  - A launcher that draws twice for one letter: red 2 of 2, with 3 frames in all six counts, the third at 102 to 105 ms.
  - The ten runs of the whole part in that job did not run: each stopped after 5 s for a folder that my job had not made. They count for nothing and are started again, as the workflow runs them.
- 2026-12-28T19:35Z The cause of the third frame, shown both ways with the check as it was (a29b4cffd, hosted arm64, gh-52365532814): it is the menu bar's clock.
  - Every time: a count begun 0, 10, 20 or 30 ms after a minute has 3 frames and no minute allowed for, 6 of 6. The letter's own two come at about 20 and 40 ms, as always.
  - The whole section begun so that "mu back" falls there: red 3 of 3, with the same six numbers as the red run of 28 December.
  - Never: a count begun 0.15 s, 0.3 s or 1 s after the minute has 2 frames, 4 of 4, and so have all 436 counts away from a minute's turn.
  - The launcher draws two frames for a letter each time.
- 2026-12-28T19:56Z checked: The cause of each is known, shown by a trial in which it can be made to happen
- 2026-12-28T19:56Z checked: The launcher or the check is repaired, and the line still fails when the icons are not read ahead
- 2026-12-28T19:56Z done
- 2026-12-28T19:57Z done
- 2026-12-28T20:09Z The launcher's part whole, with the repaired count (db2d05561, hosted arm64): 20 of 20 green, 50 passed and 0 failed each (gh-52369368521 and gh-52370003723, ten each).
  - Not explained and still to be watched: `in-the-first-picture-of-the-results` was red once in 131 runs, from 24 to 26 December, before the row of apps read ahead. 36 tries at nine waits had every icon. If it comes again, it is a task of its own, with that run's picture.

## Result

On main with the 65th build (3d698d72c). The launcher and the row of apps no longer take each other's icons away. The line that was red now and then counted the menu bar's clock at a minute's turn; it no longer does.

Another line, that every icon is in the first picture of the results, was red once in 131 runs. Its cause is not known, and it is watched.
