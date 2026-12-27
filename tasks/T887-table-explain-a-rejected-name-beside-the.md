---
id: T887
title: Table — Explain a rejected name beside the inline editor
status: done
owner: t642-table-pictures
area: kit
created: 2026-12-23
updated: 2026-12-27T03:55Z
parent: T634
preview: canvas kit/t887-edit-error: Table: why a name is refused
---

## Goal

In the Files rename sample, rename Book list.txt to Projects and press Return. A folder already uses that name. The field stays outlined, but the explanation is twelve rows away. On a short window it is easy to miss.

TableEdit exposes isInvalid. Files has no public way to put a message next to that field. Please support feedback attached to the editor without making Files guess a private test ID or calculate the position of a scrolled row. T634 has a generated example and T854 records the review.

## Thread

- 2026-12-23T15:51Z agent, iteration 1: When a new name cannot be used, the reason now stands right under the field, with a warning sign.
  - Until now it was a line at the bottom of Files' window, twelve rows away from the name.
  - It lies over the rows below and moves none of them. On the last rows, where the window ends, it goes above the field.
  - It goes away as soon as you type, and it hides while its row is scrolled out of view.
  - To look at: a short reason, a longer one, and a translated one on the first row. To try, in the table at the bottom right: press Return, type Packing, press Return again.
  - Is this the right place and look for it?
- 2026-12-26T09:11Z owner: Yes, this works. Though the red border + yellow outline design doesn't really work. Can we try red border + red ring?
- 2026-12-26T09:11Z agent, state: seen
- 2026-12-26T09:11Z agent, state: trying the red ring, a few minutes
- 2026-12-26T09:11Z agent, iteration 2: A refused name now has a red border and a red ring.
  - The row is in the accent here, as you settled it for tables today, so you see the ring as it will be. On a gray row it reads the same.
  - It is in the open window already; if the window is closed, press Open Preview.
  - Your turn: is this ring right? And should every other text field with a wrong value get the same red ring? Today they have the red border with the yellow one.
- 2026-12-27T01:44Z owner: That works. Ship it. And yes, let's use that as the standard component. Same for the tooltip, let's standardize.
- 2026-12-27T01:44Z agent, state: seen
- 2026-12-27T01:44Z agent, state: shipping it: onto today's main, then the full checks. The standard for every field goes to the kit coordinator now

## Done when

- [x] Keep the duplicate name visible beside the field at 680 × 360. Preserve focus, the draft, keyboard actions and the positions of other rows.
- [x] Check the top and bottom rows as the table scrolls. Clear the warning on correction, cancel or end of editing. Tell Apps how to use it in T634.

## Log

- 2026-12-23T15:28Z Keep the warning accessible while the editor has focus. In T634 the footer announced the conflict as a polite status. A passive overlay drawn next to the editor dropped the message from the accessibility tree in two placements. Check both the visible message and the announcement when a name is rejected.
- 2026-12-23T15:31Z started
- 2026-12-23T15:31Z The interface is proposed to the kit and apps coordinators and to Files' agent. Nothing is built.
  - An edit takes the reason as a text, error, in the place of isInvalid. The table draws it under the field, over the rows below, and moves nothing.
  - Under and not beside: beside, it covers the next column, and with a long name it runs out of the window.
  - The announcement was lost because an overlay that lets presses through is taken out of the accessibility tree. The table will keep a status of its own during the edit.
  - To prove first: the message follows its row in the same frame during a scroll; a second refusal of the same name is said again.
- 2026-12-23T15:37Z Built as agreed, on kit/t887-edit-error (7e3d4cfa1): an edit's error is drawn under the field with a warning sign, and a status beside the field says it.
  - Files needs no change on main: its use is only in a design checkout, which stays untouched.
  - A canvas entry, "Table: why a name is refused", shows a short reason, a long name with two lines, a translated one on the first row, and a table to try. Looked at in light and dark, off screen.
  - Before it goes to the owner, a trial on the build machine (20261223-153653-e570) checks what a picture cannot: that the reason follows its row in a glide, goes above at the window's end, and is said again at a second refusal.
- 2026-12-23T15:51Z preview: canvas kit/t887-edit-error: Table: why a name is refused
- 2026-12-23T15:51Z The trial in a real window passes on what matters, and the entry is with the owner (iteration 1).
  - Under the field; above it at the window's end; at its field in each of 34 pictures of a glide; gone with its row and back with it.
  - A screen reader hears the reason, and again at a second refusal. The first trial found that it did not: a status that keeps its identity is not announced for the same words. Fixed.
  - The existing checks of the inline editing still pass (28).
  - Hosted jobs gh-51372359572 and gh-51373257461; a third, gh-51373821518, puts three faults in to prove the check can fail.
  - Waiting for the owner's word on the look. Then the full run.
- 2026-12-23T15:54Z Hosted trial gh-51373821518 on e8f23232a: the check as written passes, 13 of 13.
  - Three faults put in on purpose, to see whether it can fail: the reason drawn above the field gives 4 fails, one status kept for all refusals gives 1 fail.
  - The third was missed: with the hiding taken out, all 13 still passed. The check scrolled so far that the row was gone altogether, and the reason with it.
  - The check now also looks just past the list's start and just past its end, where the row is still laid out (538819db2). Trial gh-51374495208 runs it with the hiding and without it.
- 2026-12-23T15:56Z Hosted trial gh-51374495208 on 538819db2 (arm64): the check as written passes, 14 of 14.
  - With the hiding taken out it now gives 2 fails, one just past the list's start and one just past its end. So each of the three faults put in on purpose is caught.
  - Looked at the pictures of both edges: with the fault the reason hangs over another row; as written it is gone with its row.
  - Not checked yet: a full hosted run, x86_64, macOS, a screen reader. The full run waits for the owner's word on the look (iteration 1).
- 2026-12-23T16:54Z Main now has T871 in the same file (ae4703ecd). This branch still merges with it without a conflict; the merge and the full run come after the owner's word on iteration 1.
- 2026-12-26T09:12Z The owner, 2026-12-26T09:11Z, on iteration 1: "Yes, this works. Though the red border + yellow outline design doesn't really work. Can we try red border + red ring?"
  - So the place and the form of the reason are settled. The ring is red now, in 2fe65a267, with the class a text input already has as an option. Looked at in light and dark, on a gray row and on one in the accent.
  - Asked in iteration 2: whether the ring is right, and whether every text field with a wrong value gets it.
- 2026-12-27T01:44Z The owner settled the look, on iteration 2 (2026-12-27T01:44Z): "That works. Ship it. And yes, let's use that as the standard component. Same for the tooltip, let's standardize."
  - The first part is this task: the red border with the red ring on a refused name, and the reason under the field. It goes onto main, gets its checks and is reported for landing.
  - The rest reaches past this change: every text field with a wrong value gets the same red ring, and the bubble with the reason becomes the standard one. That goes to the coordinator first.
- 2026-12-27T01:46Z On today's main: 88935dfce on kit/t887-edit-error. Two conflicts, both small; the change's own code is as the owner saw it.
  - The changes page has its entry: a refused name gives `error` with the words, in the place of `isInvalid`. The design page says the look, with the owner's words.
  - Types and 285 plain tests pass (components, cli). A hosted job runs the behavior parts around it and every picture.
  - The standard for every field is T1900, on the coordinator's word.
- 2026-12-27T02:01Z Hosted job gh-52040056819 (88935dfce, arm64): the 13 behavior parts pass, 436 checks, none failed, none not judged. The pictures failed at their first step.
  - All 8 failures are the check's, not the drawing's: it reads the reason's bubble over a row, or the field's red ring, as the row's text.
  - 58055e9ee names those rows as an exception with the reason. The same rows with nothing over them are held beside them, in the same entries, and so is the field's own text. On the Mac's drawing the check passes at both scales.
  - The later picture checks have not run on this head yet: gh-52041569169 runs them all.
- 2026-12-27T02:09Z Ready to land: 58055e9ee on kit/t887-edit-error. Hosted job gh-52041569169 (arm64) passed on it: 1303 picture checks, none failed, none not judged. The behavior parts passed on the commit before (436), which differs by one line of the picture check.
  - The entry's Linux pictures are looked at in light and dark.
  - Not verified: x86_64, a try by hand in a window on the Mac, right to left.
- 2026-12-27T02:09Z checked: Keep the duplicate name visible beside the field at 680 × 360. Preserve focus, the draft, keyboard actions and the positions of other rows.
- 2026-12-27T02:13Z The coordinator has read it and taken 58055e9ee into the thirty-sixth build. Apps is told how to use it when it is on main.
- 2026-12-27T03:53Z It is on main as de771b416, part of the thirty-sixth build, and compared with this branch's head: the field and its check are the same, and the table differs only by the text colors of T862.
  - Apps is told how to use it when the coordinator says so; that question is sent.
- 2026-12-27T03:53Z blocked: the coordinator's word that Apps can be told
- 2026-12-27T03:54Z checked: Check the top and bottom rows as the table scrolls. Clear the warning on correction, cancel or end of editing. Tell Apps how to use it in T634.
- 2026-12-27T03:54Z Apps is told how to use it, on the coordinator's word: the shape of the error field, when to give it and take it away, and that Files' own message goes.
  - The last item is ticked on the check in job gh-52040056819 (Linux, arm64), where all 14 of its readings pass:
  - On the last row, with no room below, the reason is above the field. While the list glides it keeps its place at the field.
  - It hides when its row leaves the view at the top or the bottom, and is back with the row and its draft.
  - It goes when the draft changes and at Escape. The table does not clear it by itself: the app takes it away, and Apps is told so.
  - Not verified: x86_64 by me, a try by hand in a window on the Mac, right to left.
- 2026-12-27T03:55Z done

## Result

On main in de771b416 (the thirty-sixth). A name that a table refuses has its reason in a small bubble under the field, with a red border and a red ring round it.

- No row moves. On the last rows the bubble is above the field, it goes with the row while the list scrolls, and it hides when the row leaves the view.
- An app gives the reason in edit.error and takes it away in onChange and onCancel. Apps knows.
- Not tried by hand in a window on a Mac, nor in a right to left layout.
