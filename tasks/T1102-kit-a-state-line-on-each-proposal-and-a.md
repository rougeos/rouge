---
id: T1102
title: Kit: a state line on each proposal, and a README for tests/bench
status: in-progress
owner: t642-table-pictures
area: kit
created: 2026-12-23
updated: 2026-12-23T23:28Z
blocked: finished, waits for the landing (kit/t1102-proposal-states, b6ddcb984)
parent: T1022
---

## Goal

Stage 5 of the organization plan (T1022, findings 6 and 9).

A reader who opens a proposal in `kit/docs/proposals` sees at once whether it is built, partly built, waiting or replaced, and where the text about what exists is.

`kit/tests/bench` has a README that says what each bench measures and how it is run.

Documents only: no code changes, so no workflow run.

## Done when

- [x] Each file in kit/docs/proposals has one state line under its title, in one form, checked against the code and the board
- [x] kit/tests/bench has a README that names every file in it, what it measures and how it is run
- [x] No broken link in the documents touched

## Log

- 2026-12-23T23:15Z Branch kit/t1102-proposal-states, from main. 46 proposals now, two more than the review counted.
- 2026-12-23T23:23Z Both parts are written, on kit/t1102-proposal-states at b6ddcb984 (3f38eb0aa the state lines, b6ddcb984 the README). Documents only: 50 files, +331 -120.
  - The 47 proposals: 23 built, 13 partly built, 3 open, 2 decided and not built, 5 studies, 1 deferred. Each state was checked against main's code, the documents and the board. Eight still said that nothing was built, or that the building was under way, and it had landed.
  - In the index of kit/docs, the 24 lines of what is built, deferred or a study are among the records. Three proposals had no line there.
  - tests/bench has a README with a line for each bench, tool and fixture, and says which of them a check uses. Nothing was removed: live_writes.mjs and picture_facts.mjs, which no document named, each answer a question.
  - No broken link in what was touched (a script). With today's branches only kit/docs/README.md conflicts: T820 and T741 change a line of it too.
- 2026-12-23T23:25Z checked: Each file in kit/docs/proposals has one state line under its title, in one form, checked against the code and the board
- 2026-12-23T23:25Z checked: kit/tests/bench has a README that names every file in it, what it measures and how it is run
- 2026-12-23T23:25Z checked: No broken link in the documents touched
- 2026-12-23T23:28Z blocked: finished, waits for the landing (kit/t1102-proposal-states, b6ddcb984)
