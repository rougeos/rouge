---
id: T2389
title: Desktop: the Wi-Fi password's question closes at once when it is opened from the bar's menu
status: done
owner: t2389-question-stays
area: kit
created: 2026-12-28
updated: 2026-12-28T19:56Z
parent: T1897
---

## Goal

In the bar's Wi-Fi menu, a press on a network that needs a password should open a small question with a field for the password.

In a trial with a made-up Wi-Fi and the real pieces of the desktop, the question is gone as soon as it opens. The menu closes first, and the compositor then refuses to give the question the keyboard, because the bar has neither the keyboard nor the pointer at that moment.

In the column of controls the question opens, but a typed letter did not arrive. Why is not known yet.

The field is on main since the 57th build, so the next image for the test PC has it.

## Done when

- [x] In the running desktop, choosing a network that needs a password in the bar's menu opens the question for it, and it stays until it is answered or dismissed
- [x] Letters typed then arrive in its field, in the bar's question and in the column's
- [x] A press elsewhere and Escape still close it, and no app can take the keyboard this way without a press of the person
- [x] A check of the real pieces under our compositor holds it, seen red with the change taken out

## Log

- 2026-12-28T13:40Z started
- 2026-12-28T13:46Z A check of the real pieces is written (the bar with and without a window, the column; by a press and by the keys; answer, Escape, a press elsewhere). Hosted job gh-52307933625 shows the fault as it is.
- 2026-12-28T13:51Z Seen in gh-52307933625 with the real pieces: the compositor refuses the question's grab, as the bar's client has neither the keyboard nor the pointer once its menu is closed. Chosen by the keys with the pointer still on the item, the question opens, takes a letter and is answered. Proposed to the coordinator: a popup may follow a bar's menu, once for the press that chose.
- 2026-12-28T14:12Z The compositor's rule is built and seen to work: hosted job gh-52309165523, head d9d719660.
  - Clean: the new step passed on both renderers, the steps beside it 955 lines passed and none failed, and all 41 lines of the real pieces passed (the bar with a window, the bar without one, the column).
  - The column's letter does arrive (open, letter, Return, answered). So the missing letter in T1897's check is not a fault of the column; I put it down to that check reading a word (`filled`) that a labelled field in a popup never shows, which I read in the code and did not run.
  - The job itself ended red, because four of its deliberate faults were not caught by my checks: "opens" passed for a question that is refused at once, and three refusals held for another reason than the rule under test. The checks are made stricter in 67b0b5261.
  - That head also spends the press when a popup is refused. It has not run before; job gh-52312420233 runs it now, clean and with ten faults.
- 2026-12-28T14:12Z Correction to the entry before: the real pieces' clean lines were 42, not 41 (14 for each of the three places).
- 2026-12-28T14:31Z Hosted job gh-52312420233 (head 67b0b5261) ended red in the clean run: of the new step one line failed on both renderers, a second popup after a first one that was refused. All 42 lines of the real pieces passed, and the steps beside it.
  - The rule is written anew in e6e86de32: what a menu of the bar leaves is kept apart from all other input, for one popup; and moving from title to title is held by checks of its own, with a menu that stays open longer than a second. The step now reads the reason of each refusal in the compositor's log.
  - Not compiled or run before: gh-52315928843 runs the clean checks and the real pieces, gh-52315948736 one fault for each condition (19).
- 2026-12-28T14:36Z gh-52315948736 (head e6e86de32): the new rule compiles, and 28 of the step's 29 lines passed; no fault was tried, as the clean run was red.
  - The one red line was the check's own fault: it typed a letter between two popups, which is a press of its own. Repaired in 2f7187138; the step also runs on one renderer only now, as it looks at nothing drawn (43 s).
  - gh-52316854009 runs the 19 faults on it. gh-52315928843 still runs the steps beside it and the real pieces on the head before.
- 2026-12-28T14:36Z Correction to the entry before: the step has 30 lines, of which 29 passed.
- 2026-12-28T14:45Z The branch stands on kit/joint-63 now: head 2159a477d, types clean. T1897's part runs the bar beside the column.
  - T1897 saw no desktop come up with this branch's compositor beside the kit of joint-62. By reading: that kit writes a line (zones) in the desktop's file which the older compositor refuses. gh-52318291827 on the merged head is to confirm it; it also runs the steps and the real pieces.
- 2026-12-28T14:49Z Head 208c0b97e: on kit/joint-63, with T780's repair (kit/t780-menu) merged as asked, and the line of T455 as the coordinator ruled, in a commit of its own (eb512949e).
  - gh-52315928843 (head e6e86de32) is read: all 36 lines of the question and all 30 of the shell's menus passed with the new rule, the third title among them. Beside the check's own fault, repaired since, one line of T455 was red on both renderers, which is the one ruled on.
  - gh-52318921373 runs the new head: T2389's step, fifteen steps beside it, four parts (the dock's among them) and three faults. gh-52316854009 has the nineteen faults on the rule.
- 2026-12-28T15:01Z Head 3f4fafe98, on kit/joint-63 at 954c57321, which has T780's repair. gh-52321125737 runs it (steps, four parts, three faults); gh-52316854009 still runs the nineteen faults on the rule.
- 2026-12-28T15:08Z gh-52318921373 (208c0b97e) read: the compositor's step passes on both renderers, the fifteen steps beside it 1307 PASS and 0 FAIL.
  - Real pieces: wifi-question-stays 36 PASS, wifi-question 46, shell-menus 30, none red.
  - The dock's part stopped at its third line: the job had not built the system helper, so the dock had no apps. No fault was tried because of it.
  - gh-52322412627 (3f4fafe98) runs the parts again with the helper, then the faults.
- 2026-12-28T15:23Z gh-52316854009: the step is green and each of nineteen faults put into the rule is seen by the line it names.
  - gh-52321125737 (3f4fafe98): the step, the fifteen beside it (1307 PASS), dock, shell-menus and the bar's question are green. The column's question once opened and closed again at once.
  - Its cause is the library's, older than this branch: a chosen menu gives the keyboard back itself, and that was read as the window being left, which closes what is open.
  - Repaired in 3c827c417, with a check that holds the order; gh-52325258130 runs it.
  - 22a16dda7: the compositor's rule at its edges, with a line for each; gh-52324537882 runs it and seven faults.
- 2026-12-28T15:36Z gh-52324537882 (22a16dda7) passed: the step menu_followed is green with 33 lines, and seven faults, one for each changed or new line of the compositor, are each seen by the line they name.
  - bcb0b70a0: kit/joint-63 at c096ddacb merged. The framework's run with the x86_64 and macOS jobs and the compositor's run are started on it, as the coordinator asked.
- 2026-12-28T15:57Z bcb0b70a0: the compositor's run 52327496068 passed, 8 of 8 parts on arm64 and on x86_64.
  - The framework's run 52327477474: every arm64 job and macOS green but behaviour-7, red by launcher.right-at-another-scale alone, a fault of that check with a task of its own.
  - gh-52325258130 (3c827c417): eight parts clean, none red; without the compositor's rule five named lines are red, without the titles' line one, without the library's first half one.
  - The library's second half was not seen: the check held the wrong order. 6e1482183 holds the right one, in the check and its hook only; gh-52331175705 runs it.
- 2026-12-28T15:59Z checked: In the running desktop, choosing a network that needs a password in the bar's menu opens the question for it, and it stays until it is answered or dismissed
- 2026-12-28T15:59Z checked: Letters typed then arrive in its field, in the bar's question and in the column's
- 2026-12-28T15:59Z checked: A press elsewhere and Escape still close it, and no app can take the keyboard this way without a press of the person
- 2026-12-28T15:59Z checked: A check of the real pieces under our compositor holds it, seen red with the change taken out
- 2026-12-28T15:59Z On main with the 63rd, 0076a2596: all 15 files are as in bcb0b70a0, compared one by one.
  - The four items are ticked on the hosted jobs with the real pieces under our compositor (gh-52322412627, gh-52324537882, gh-52325258130) and on the compositor's run 52327496068. Nothing was tried on real hardware or with the real network service.
  - Still open: job gh-52331175705, for the commit that puts one check in its right order (6e1482183); it goes into the 64th by itself.
- 2026-12-28T15:59Z Kit coordinator: on main with the 63rd build (0076a2596). Whole runs of kit and of the compositor green on arm64 but for one known line of a check (T2396); x86_64 runs on main now.
- 2026-12-28T16:00Z done
- 2026-12-28T16:12Z Job gh-52331175705 passed (6e1482183): the real pieces clean, then each half of the library's condition taken out is red by its own line, late-asked and late-open. The commit goes into the 64th by itself; it changes a check, its test bundle and the checks' hook.
- 2026-12-28T17:39Z A line more for the check of the real pieces (6d9fca2ff, kit/t2389-question-by-key, on T1790's branch): the Wi-Fi menu reached by the keys alone, before a press on the bar and after one.
  - Job gh-52347552648: after a press it is red with the renderer as pinned and green with T1790's patch, 56 of 56. It lands with T1790's arrows and the pin that has the patch, not before.
- 2026-12-28T19:56Z On main with the 65th build (3d698d72c). A rule for who has the keyboard after a menu of the bar, with its check.

## Result

On main with the 63rd build (0076a2596). A network chosen in the bar's menu opens its question, which stays, and what is typed arrives in its field. A press elsewhere and Escape close it. No app gets the keyboard this way without a press of the person.
