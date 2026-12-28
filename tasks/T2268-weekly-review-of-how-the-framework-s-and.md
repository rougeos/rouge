---
id: T2268
title: Weekly review of how the framework's and the desktop's part of the repository is organized
status: done
owner: t-org-review
area: kit
created: 2026-12-28
updated: 2026-12-28T03:09Z
---

## Goal

Once a week each coordinator has its part of the repository reviewed for how it is organized (AGENTS.md). For this part it is owed: the last one is T123, of 2026-12-18, whose stages are done but for the interface proposals I1 to I15.

The repository has grown much since. Seen at first sight on 2026-12-28: the compositor's check is one file of 34,368 lines; the compositor's README has 311 KB, the list of changes 242 KB, the plan 145 KB, and the page on the checks 110 KB, which is more than an agent can read before it starts.

Wanted is what helps the next person or agent find a thing, change it in one place and run only what it touches. Not wanted is a change for tidiness alone: every branch in flight pays for a move.

## Done when

- [x] A ranked list of what is out of place, each with its evidence, its cost and which branches in flight it would disturb, read and judged by the coordinator
- [x] The accepted stages that disturb no branch are on main, with the same checks and the same counts before and after
- [x] Each accepted stage that has to wait has a task that says what it waits for

## Log

- 2026-12-28T01:20Z started
- 2026-12-28T01:31Z started
- 2026-12-28T01:31Z Organization review begun: read the brief, the last review (T123), now measuring large files and pages.
- 2026-12-28T01:43Z Review handed in to the coordinator: 13 ranked rows, the ten largest files, the first five written out to be carried out, I1 to I15 checked on main. No tracked file changed, no build or test run.
- 2026-12-28T01:47Z Four commits on kit/t2268-organization: steps as files, the compositor start's options, the four index lines, changes as a file an entry. Hosted jobs gh-52204531805 (steps) and gh-52204638224 (start) under way.
- 2026-12-28T01:50Z Steps as files proven on hosted job gh-52204531805: the 8 shards' lists (258 pairs) are the same before and after; a trial step file was found by --only and by its shard (260 pairs), its false check turned both red (1 failed, 2 failed); a file without two numbers, without a step, with a taken name or importing another step is refused.
- 2026-12-28T01:53Z Compositor start's options proven on hosted job gh-52204638224: painter, see-through-start, presented, several-surfaces and shape on our compositor, 170 PASS and no FAIL or UNJUDGED; a picture read in pieces is byte for byte the one read a byte at a time, and size, renderer and further arguments are taken. Waiting for the desktop workflow, run 52204702533.
- 2026-12-28T02:02Z Desktop workflow run 52204702533 green on kit/t2268-organization (arm64): all eight parts of the compositor's check ran their 258 pairs, 0 failed, 0 UNJUDGED, none from a step file. The four commits wait for the coordinator to read and land them.
- 2026-12-28T02:03Z The review is judged. On main (cf38ae289): a new step of the compositor's check is a file of its own; one way to start our compositor for a check, with its answers read in pieces; a change's note for apps is a file of its own; four pages back in the index; AGENTS.md has 424 bytes of room again.
  - The plan is one page again (9 KB for 146); the old one is kept as history.
  - Next: two pure moves, the shards' history out of the checks' page and the check's description out of the compositor's README.
- 2026-12-28T02:04Z Two documents moves on kit/t2268-docs: the shards' history from the checks page to kit/docs/records/shards.md, and the compositor README's Check section to desktop/compositor/docs/check.md. Compared line by line: each moved block is whole and in order, only links and pointers differ, and no link or anchor on the touched pages is broken. No run: documents only.
- 2026-12-28T03:09Z checked: A ranked list of what is out of place, each with its evidence, its cost and which branches in flight it would disturb, read and judged by the coordinator
- 2026-12-28T03:09Z checked: The accepted stages that disturb no branch are on main, with the same checks and the same counts before and after
- 2026-12-28T03:09Z checked: Each accepted stage that has to wait has a task that says what it waits for
- 2026-12-28T03:09Z done

## Result

The review is read and judged, and what disturbs no branch is on main (cf38ae289, 3631de379): a new step of the compositor's check is a file of its own; there is one way to start our compositor for a check; a change's note for apps is a file of its own; the plan is one page; the check's description and the shards' history have pages of their own.

What waits has its task: the names an app writes (T2291) and the old work folders (T2288). The large source files stay as they are while so many branches touch them.
