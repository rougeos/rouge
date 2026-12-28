---
id: T2389
title: Desktop: the Wi-Fi password's question closes at once when it is opened from the bar's menu
status: in-progress
owner: t2389-question-stays
area: kit
created: 2026-12-28
updated: 2026-12-28T14:36Z
parent: T1897
---

## Goal

In the bar's Wi-Fi menu, a press on a network that needs a password should open a small question with a field for the password.

In a trial with a made-up Wi-Fi and the real pieces of the desktop, the question is gone as soon as it opens. The menu closes first, and the compositor then refuses to give the question the keyboard, because the bar has neither the keyboard nor the pointer at that moment.

In the column of controls the question opens, but a typed letter did not arrive. Why is not known yet.

The field is on main since the 57th build, so the next image for the test PC has it.

## Done when

- [ ] In the running desktop, choosing a network that needs a password in the bar's menu opens the question for it, and it stays until it is answered or dismissed
- [ ] Letters typed then arrive in its field, in the bar's question and in the column's
- [ ] A press elsewhere and Escape still close it, and no app can take the keyboard this way without a press of the person
- [ ] A check of the real pieces under our compositor holds it, seen red with the change taken out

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
