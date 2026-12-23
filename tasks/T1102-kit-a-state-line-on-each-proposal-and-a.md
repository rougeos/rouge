---
id: T1102
title: Kit: a state line on each proposal, and a README for tests/bench
status: in-progress
owner: t642-table-pictures
area: kit
created: 2026-12-23
updated: 2026-12-23T23:15Z
parent: T1022
---

## Goal

Stage 5 of the organization plan (T1022, findings 6 and 9).

A reader who opens a proposal in `kit/docs/proposals` sees at once whether it is built, partly built, waiting or replaced, and where the text about what exists is.

`kit/tests/bench` has a README that says what each bench measures and how it is run.

Documents only: no code changes, so no workflow run.

## Done when

- [ ] Each file in kit/docs/proposals has one state line under its title, in one form, checked against the code and the board
- [ ] kit/tests/bench has a README that names every file in it, what it measures and how it is run
- [ ] No broken link in the documents touched

## Log

- 2026-12-23T23:15Z Branch kit/t1102-proposal-states, from main. 46 proposals now, two more than the review counted.
