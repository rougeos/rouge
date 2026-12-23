---
id: T1037
title: Checks: the helpers of behaviour.py move to tests/lib
status: in-progress
owner: t642-table-pictures
area: kit
created: 2026-12-23
updated: 2026-12-23T21:04Z
---

## Goal

Stage 1 of the organization review (kit/docs/organization-review/2026-12-23.md, finding 2; T1022).

packages/components/test/behaviour.py is a check, and 89 other files import it for its helpers: the verdicts, waiting, clicking, reading the tree. A check that needs only one of them loads all the others, which is how a macOS step came to need files made for Linux.

The helpers move to tests/lib, in moves only, with no change of behavior, one commit a group. The checks then import them from there.

The coordinator, 2026-12-23: "the shared helpers out of behaviour.py into tests/lib, on a branch from kit/joint-e0 as it is after my next push, in moves only, no change of behaviour, one commit a group."

## Done when

- [ ] The helpers other checks take from behaviour.py live in tests/lib, and nobody imports behaviour.py for them
- [ ] Every commit only moves code: no line inside a helper is edited, and the names stay
- [ ] The same checks run with the same names and the same counts, before and after

## Log

- 2026-12-23T20:52Z started
- 2026-12-23T20:54Z The moves are made on kit/t1037-check-helpers, from kit/joint-e0 561377b63, one commit a group: tests/lib/checks.py (the verdicts), driving.py (keys, clicks, waiting), reading.py (the app's tree).
  - A script compared them: 18 helpers are the same text, 26 that only behaviour.py uses stayed, and the 92 checks that changed bind the same names. Four files had the path to tests/lib only through behaviour.py and now set it themselves.
  - behaviour.py takes the names back, so branches in flight and the apps' two checks go on working.
- 2026-12-23T20:55Z Pushed: kit/t1037-check-helpers 0013b70da, four commits. One hosted job, gh-51435942970, runs 18 parts with the move and again without it, and loads every check's file both ways; the verdicts' names are compared.
- 2026-12-23T21:04Z Merged the joint tree at 2307dd7cf, as the coordinator offered: no conflict. The new pinch check now takes its verdicts from tests/lib as well. Head b06a6d549.
