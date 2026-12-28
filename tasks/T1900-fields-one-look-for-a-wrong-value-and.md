---
id: T1900
title: Fields: one look for a wrong value, and one bubble that says why
status: done
owner: t642-table-pictures
area: kit
created: 2026-12-27
updated: 2026-12-28T13:05Z
parent: T887
preview: canvas kit/t1900-field-reason: Text input: why a value is refused
---

## Goal

A value that cannot be used looks the same everywhere, and its reason stands beside it in the same way.

The owner, 2026-12-27, on the refused name in a table (T887): "That works. Ship it. And yes, let's use that as the standard component. Same for the tooltip, let's standardize."

- The look is settled there: a red border with a red ring, and the reason right under the field, with a warning sign, over what is below it. It moves nothing.
- Today a text field has a red border inside the yellow ring, and a form writes the reason on a line of its own that pushes the rest down.
- The password's field on the locked screen keeps its own answer.

It comes after T887 is on main.

## Choice

Should every text field in a form show a refused value this way?

It is the look you settled in a table: a red border, a red ring, and the reason in a bubble under the field.

In a form the bubble covers the label of the next field, and part of that field when the reason has two lines. It is there only while the keyboard is in the refused field. On the other refused fields a red border and a warning sign stay.

Press Open Preview, then Add in the last form.

1. Yes, as it is drawn
2. The reason on a line of its own that moves the rest down, with the red ring
3. Another look: I say what to change

Lean: 1

## Answer

- 2026-12-28T08:59Z wrote: Gave feedback.

## Thread

- 2026-12-27T01:55Z agent, iteration 1: the red ring and the bubble you settled for a name in a table, now in a form
  - the first form is today's look, beside the new one; then the same form after you go on to the next field, a reason on two lines, and one at the window's lower edge
  - to try, in the last form: press Add. The first refused field gets the keyboard and shows why. Tab on, come back, correct it
  - the reason moves nothing, so in a form it covers the next field's label while you are in the field. Only the field with the keyboard shows its reason and a ring; the other refused ones have a red border and a warning sign
  - your turn: the question on this task
- 2026-12-28T08:59Z owner: - No need to keep a little sign when not focused, just open the tooltip when focused.
  - Otherwise it's good. Ship it.
- 2026-12-28T08:59Z agent, state: Working on it: the sign leaves the field, the bubble stays with the keyboard. Then the checks, and it goes in.

## Done when

- [x] Every text field of the library with a wrong value has the red border and the red ring, and no other look for it is left
- [x] One component of the library draws the reason, for a name in a table, a field and a text area; an app gives the text and nothing else
- [x] The owner has seen it in a form with several fields, one of them refused
- [x] A screen reader says the reason with the field, and when it comes while the field has the keyboard
- [x] The apps' coordinator knows what changes for them, and the places that draw a reason of their own are listed

## Log

- 2026-12-27T01:48Z started
- 2026-12-27T01:48Z Begun on kit/t1900-field-reason, cut from T887's head (88935dfce), so that the owner's round can be prepared while T887 is checked. Read first:
  - Three places mark a wrong value today: a text field, a text area, and the name in a table. The email example writes its reason on a line of its own; so does New Task's dialog in the Tasks app, for a failure that is no field's. The locked screen's password keeps its own answer.
  - The library has no rule for which field gets the keyboard when a form is refused. It has the means: the framework gives the focus to the first thing inside an element that can take it, in the frame of the same change.
- 2026-12-27T01:53Z The first form is written and pushed (d46036cea on kit/t1900-field-reason, on T887's head), no Rust in it. 194 plain tests and the types pass; the owner's entry is drawn in light and dark and looked at.
  - A text input and a text area take `error`, the words, as the table's name field does. One component draws the bubble for all three.
  - The bubble belongs to the field that has the keyboard. The other refused fields keep the red border and get a warning sign at their end; the reason is read again by going back, or by resting the pointer there. A screen reader has it as the field's description all the time.
  - The entry shows a form as today, with the keyboard in the refused field, after going on to the next one, with a reason on two lines, at the window's lower edge, and one to try.
  - A trial on a hosted runner (gh-52040707890) drives a real form with the keyboard, the pointer and an assistive client, before the owner is asked.
- 2026-12-27T01:55Z preview: canvas kit/t1900-field-reason: Text input: why a value is refused
- 2026-12-27T01:55Z asked: Should every text field in a form show a refused value this way? It is the look you settled in a table: a red border, a red ring, and the reason in a bubble under the field. In a form the bubble covers the label of the next field, and part of that field when the reason has two lines. It is there only while the keyboard is in the refused field. On the other refused fields a red border and a warning sign stay. Press Open Preview, then Add in the last form. (1: Yes, as it is drawn; 2: The reason on a line of its own that moves the rest down, with the red ring; 3: Another look: I say what to change)
- 2026-12-27T01:55Z blocked: the owner's word on the look in a form (iteration 1)
- 2026-12-27T01:55Z Iteration 1 is with the owner (2cb278ff3), with a question: is this the look for every text field in a form? Lean yes.
  - On the coordinator's word nothing shows for a resting pointer: the reason comes back with the keyboard.
  - The trial gh-52040707890 passed on a real form, before that last change: Add gives the keyboard to the first refused field, a second Add with nothing corrected does it again, Tab moves the bubble on and leaves the sign, typing takes the reason away, and Return says the reason again to an assistive client. Its pictures are looked at.
  - After a yes: the checks, the design page, the changes page, the email example, and one call for the first refused field of a form.
- 2026-12-27T01:59Z The coordinator's word (#12457): no call of the framework's own for the first refused field for now. The app names the field and gives it the keyboard with `native.focusFirst`; the changes page and the form example show it in three lines. A call that finds the field by itself comes when a second app asks for it.
- 2026-12-28T08:59Z answered: Gave feedback.
- 2026-12-28T08:59Z started
- 2026-12-28T08:59Z The owner's word, 2026-12-28T08:59Z: "No need to keep a little sign when not focused, just open the tooltip when focused. Otherwise it's good. Ship it."
  - So a refused field without the keyboard has its red border and nothing else. The bubble with the reason, and its own sign, open when the field has the keyboard. The design is settled; the checks begin.
- 2026-12-28T09:10Z On today's main as branch kit/t1900-on-main, 31517be18: the sign is gone from an unfocused field, which keeps its red border alone. `PasswordInput` takes `error` too, and a name in a table has its reason as the field's description.
  - Written: a check with the session's keyboard and pointer (part `field-reason`), a rule that every field of the library shows a refused value the same way, the design text, the note for the apps, and the form example.
  - Types and the plain tests pass. Two hosted jobs run: the parts that touch a field, and every picture.
- 2026-12-28T09:25Z Hosted run gh-52263514128 (arm64, with our compositor built): the locked screen's program, the lock screen, the kept focus, the edit menu and the dismissed popups pass, 216 checks. The new check of the form failed in 10 lines, and each was its own mistake:
  - it read the red of a field's round corners as something red inside the field;
  - it clicked a button to have the app take a reason away, and the click took the keyboard from the field.
  - Both are repaired (aa5fa3b03). The pictures' first run found the two-line reason cut at the entry's edge; its case has moved. Now running: every picture again, and the 16 faults put back one at a time.
- 2026-12-28T09:28Z Every picture check passes on arm64 (run gh-52264049480), light and dark, at scale 1 and 2. Looked at: the form, the text input's states, the text area, the password input, a name in a table, the example and the locked screen.
  - An incorrect password on the locked screen now has the red ring too, in the place of the yellow one: it is the same field.
- 2026-12-28T09:39Z Run gh-52263301608 (arm64): types, 2,860 plain tests and 704 checks of the parts that touch a field pass: the fields and their caret, menus, dialogs, passwords, spelling, assistive technology, a name edited in a table. The reason of a refused name in a table is now read as its field's description too.
  - The 10 lines that failed are the form's own check as it was before its repair. Two lines need our compositor and were not judged there; they run on x86_64 with it.
- 2026-12-28T09:50Z Run gh-52266332713 (arm64, d8ccc2efc): the form's check passes, 20 of 20, and the table's, 46 of 46. 16 faults were put back one at a time and each was seen by the line meant for it, among them the sign in a field without the keyboard, the description only with the keyboard, the yellow ring, and a reason that is not said.
  - Every picture passes on x86_64 too (gh-52266220099). What is left is the field parts on x86_64.
- 2026-12-28T10:17Z checked: Every text field of the library with a wrong value has the red border and the red ring, and no other look for it is left
- 2026-12-28T10:17Z checked: One component of the library draws the reason, for a name in a table, a field and a text area; an app gives the text and nothing else
- 2026-12-28T10:17Z checked: The owner has seen it in a form with several fields, one of them refused
- 2026-12-28T10:17Z checked: A screen reader says the reason with the field, and when it comes while the field has the keyboard
- 2026-12-28T10:17Z Handed in: kit/t1900-on-main, d8ccc2efc. The field parts pass on x86_64 too, 599 checks, with types and 2,860 plain tests (gh-52269872283); the parts under our compositor there, 282 (gh-52268032287).
  - It merges with today's main without a conflict.
  - Places that draw a reason of their own: the name in Files' Save As dialog, which is for Apps to move to `error`; the Wi-Fi password's popover (T1897), when this is on main. The locked screen keeps its own line. The Tasks app's lines say that sending failed, which is no field's reason, and stay.
  - Left for the landing: Apps and T1897 are told.
- 2026-12-28T10:17Z blocked: Handed in at d8ccc2efc; waits for the coordinator to land it.
- 2026-12-28T13:05Z done
- 2026-12-28T13:05Z checked: The apps' coordinator knows what changes for them, and the places that draw a reason of their own are listed

## Result

On main with the 57th build (0ed72e1f4 in its trial, landed as 151f0c726). A field takes `error`, turns red and says the reason under itself while it has the keyboard. Apps is told.
