---
id: T1076
title: Checks: the helpers of painter.py move to tests/lib
status: done
owner: t642-table-pictures
area: kit
created: 2026-12-23
updated: 2026-12-24T02:26Z
parent: T1022
---

## Goal

The second half of stage 1 of the organization review (kit/docs/organization-review/2026-12-23.md, finding 2; the first half was T1037).

packages/components/test/painter.py is the check of the desktop's painter. 31 other files import it for the compositor's path, its control socket, waiting and reading pictures.

The helpers move to tests/lib by the same script, in moves only.

The coordinator, 2026-12-23: "painter.py's helpers, the same move by the same script, as a new task of area kit (parent T1022), from kit/joint-e2 once I tell you that its full run has begun, for the sixth tree. A check that a branch in flight has written keeps working through the old names, as now."

## Done when

- [x] The helpers other checks take from painter.py live in tests/lib, and no check of kit imports painter.py for them
- [x] Every commit only moves code: no line inside a helper is edited, and the old names go on working
- [x] The same checks run with the same names and the same counts, before and after

## Log

- 2026-12-23T22:03Z Prepared, nothing committed: the script of T1037 moves two groups, tests/lib/compositor.py (the binary's place, a start, the control socket, waiting by the clock) and tests/lib/pixels.py (reading its pictures). 31 checks change.
  - painter.py's wait_for keeps its name and is another function than the one in driving.py (it waits by the clock, not by tries), so the two stay apart.
  - desktop_look.py goes on taking the painter's own bundle from painter.py, which is where it belongs.
  - It starts from kit/joint-e2 when the coordinator says that its full run has begun.
- 2026-12-23T22:03Z blocked: Waits for the coordinator's word that the full run of kit/joint-e2 has begun; the script is ready.
- 2026-12-23T22:11Z started
- 2026-12-23T22:12Z The move is made and pushed: kit/t1076-painter-helpers d097a2611, three commits on kit/joint-e2 d04917fda. tests/lib/compositor.py runs our compositor and talks to it, tests/lib/pixels.py reads its pictures.
  - A script compared the commits: 10 helpers are the same text, 25 stayed, and 31 checks bind the same names. several_surfaces.py named the painter's module for three of them and names compositor now, by hand.
  - Two hosted jobs run the 29 parts that hold a changed file, with the move and without it. They start when the full run of kit/joint-e2 has built the module and the compositor they take.
- 2026-12-23T22:41Z Two hosted jobs, arm64, with our compositor: 14 parts give 486 passes and 4 not judged (gh-51451937556), 15 parts give 423 passes (gh-51451948620). Without the move both give the same, name for name and in the same order. No failure.
  - The 4 not judged ask for a root or a user namespace that the runner does not allow, with the move and without it.
- 2026-12-23T22:41Z checked: The helpers other checks take from painter.py live in tests/lib, and no check of kit imports painter.py for them
- 2026-12-23T22:41Z checked: Every commit only moves code: no line inside a helper is edited, and the old names go on working
- 2026-12-23T22:41Z checked: The same checks run with the same names and the same counts, before and after
- 2026-12-23T22:41Z blocked: Finished and reported: kit/t1076-painter-helpers d097a2611, for the sixth tree. Waits for the coordinator to take it.
- 2026-12-24T02:26Z done

## Result

On main in 55879a0ac; kit run 51486420154 and desktop run 51480052883, read job by job (Linux arm64 and macOS).
