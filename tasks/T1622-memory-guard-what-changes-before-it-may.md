---
id: T1622
title: Memory guard: what changes before it may pause apps
status: in-progress
owner: t1308-guard
area: os
created: 2026-12-26
updated: 2026-12-27T20:09Z
blocked: Accepted, pausing off; lands with the fifteenth. Before pausing is switched on: the desktop's dialog, and both outside readers once more
parent: T1308
---

## Goal

The memory guard may pause apps when memory runs out, and nobody at the computer can be hurt by it.

The guard lands as a watcher: it writes down when it would pause, and pauses nothing. The second reading, on 2026-12-26, judged it with pausing switched on. It found three things that have to change first, and four smaller ones. None of them touches what is shipped.

The desktop's dialog (T1485) and this come before the switch. The switch itself is a change of its own, with a full run and a trial on the test PC.

## Done when

- [ ] The three points that must change and the smaller ones are repaired, each with a test that fails without the repair
- [ ] An app of ours that was ended while paused opens again
- [ ] One person's programs cannot end the pause for the others, tried in a test
- [ ] Both outside harnesses have read the guard as it is after that

## Log

- 2026-12-26T12:08Z Codex has read the guard too. Its points are again about pausing, not about what lands. Beside the first reader's: a group that is renamed or moved while it is paused, a list that cannot be read at a start, freeing memory that goes on after "go on", and readings that failed and count as calm. The full text is with the OS coordinator.
- 2026-12-27T14:58Z started
- 2026-12-27T14:58Z Branch base/guard-pause from main, own worktree. First: each point of the two readings as a failing test, and a page on pushing a paused app's memory out.
- 2026-12-27T15:51Z Repairs for the review points and the memory push written; unit and helper tests pass. Now: each test run with its repair undone. A check of mine used up the inodes of the build machine's /tmp for a while; cleared.
- 2026-12-27T15:53Z Review points repaired on base/guard-pause (066b6fd3a); 66 unit and 2 helper tests pass, each new one failed with its repair undone. Pausing stays off. Waiting for the image run [integrity:memory] (52133346231).
- 2026-12-27T17:40Z Review points repaired and pushed to base/guard-pause; base run [integrity:memory] and accounts-root started. Pausing stays off.
- 2026-12-27T18:06Z Third reading: the form changes (wish against fact); writing the all-orders test first, to run on today's code.
- 2026-12-27T18:17Z The third reading's points are sorted. The core gets a simpler form instead of single repairs: one table of what is wanted and what is known, one function that compares them, and a test that tries every order of events against a stand-in kernel. Pausing stays off.
- 2026-12-27T18:40Z Rebuilt as wish against fact, with the all-orders test; green locally, committed, not pushed: it came out larger, so the coordinator sees it first.
- 2026-12-27T18:49Z Four points done, main merged, one stale and one reworded guest check; pushed for [integrity:memory].
- 2026-12-27T20:08Z base/guard-pause at 9eea99ea0: base run and accounts-root green; with the coordinator to merge, pausing off.
- 2026-12-27T20:09Z blocked: Accepted, pausing off; lands with the fifteenth. Before pausing is switched on: the desktop's dialog, and both outside readers once more
