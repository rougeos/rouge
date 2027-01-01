---
id: T3120
title: Code: a pass over what would gain from being put in order
status: in-progress
owner: kit-coordinator
area: kit
created: 2027-01-01
updated: 2027-01-01T22:04Z
parent: T3101
---

## Goal

The owner, 2027-01-01, on T3101: “Regardless of Effect or not, let's do a pass to identify places in the current codebase that could benefit from refactoring, using common helpers, moving files around for better structure.”

Looked for: the same thing written several times that one helper could do; files that have grown too large or hold several things; folders in which a thing is not where one looks for it; code that nobody uses; two ways of doing one thing.

It is a reading first. Nothing is moved before the list has been read and put in order, as a moved file costs every branch that is open. Kit reads kit/ and desktop/, Apps reads apps/.

## Done when

- [x] A list of the places worth changing in kit/ and desktop/, each with what is wrong today, what it would be, its size, its risk and what it saves
- [x] The same for apps/, by Apps, in the same form
- [x] The owner has the short version: what we do, in which order, and what we leave alone
- [ ] The first pieces are done, each with no change in behavior

## Log

- 2027-01-01T21:32Z started
- 2027-01-01T21:32Z Reading kit/ and desktop/ as on kit/joint-94, read only; findings will go to build/handoff-kit/T3120-findings.md (kit-coordinator's reader)
- 2027-01-01T21:47Z Read so far: sizes, churn, merge conflicts, copies in Rust/TS/Python, unused code; writing the findings now
- 2027-01-01T21:47Z Reading of kit/ and desktop/ written, 15 findings with places and a leave-alone list (build/handoff-kit/T3120-findings.md, not tracked); nothing changed or run
- 2027-01-01T21:48Z The reading of apps/ is done: 15 findings, first a wait missing when Settings and Task Manager reopen their window database, then search folding, Preview's duplicate canvas component and test set-up; no code changed.
- 2027-01-01T21:49Z The reading of apps/ was checked by the coordinator: its first two findings are faults and are repaired as T3123. The rest goes into the one list with Kit’s findings, for the owner. Nothing is moved before that.
- 2027-01-01T22:03Z The owner's short version is written from both readings, Apps has read it: build/handoff-kit/T3120-one-list.md. In the order: shared tools of the tests, state.rs, notes of the renderer's changes, the compositor's big test, reconciler.ts, Preview's canvas, Software's tests
- 2027-01-01T22:04Z For the owner, in short: about 30 places were found. Hardly anything is unused and little is written twice; what costs time is a few very large files in which branches collide. Nothing here changes what a person sees.
  - In this order, each with the same tests and results before and after:
  - 1. Tools that about 50 tests borrow from other tests get a place of their own (now, about a day)
  - 2. The compositor's state.rs, 5,500 lines, becomes five files (right after desktop 95)
  - 3. One note for each of our changes to the renderer, in place of one file of 4,000 lines (with T3121)
  - 4. The compositor's big test, 37,000 lines, goes into its folder step by step
  - 5. reconciler.ts becomes three files, once the clipboard has landed
  - 6. The canvas shows the real Preview, and its older second copy goes (after T3125)
  - 7. Software's tests get one file for each part (before T3124)
  - Left alone: long files with one subject, and places that look alike but differ on purpose.
  - Two findings were faults and are repaired now (T3123).
- 2027-01-01T22:04Z checked: A list of the places worth changing in kit/ and desktop/, each with what is wrong today, what it would be, its size, its risk and what it saves
- 2027-01-01T22:04Z checked: The same for apps/, by Apps, in the same form
- 2027-01-01T22:04Z checked: The owner has the short version: what we do, in which order, and what we leave alone
