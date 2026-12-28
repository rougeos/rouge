---
id: T2268
title: Weekly review of how the framework's and the desktop's part of the repository is organized
status: in-progress
owner: t-org-review
area: kit
created: 2026-12-28
updated: 2026-12-28T01:31Z
---

## Goal

Once a week each coordinator has its part of the repository reviewed for how it is organized (AGENTS.md). For this part it is owed: the last one is T123, of 2026-12-18, whose stages are done but for the interface proposals I1 to I15.

The repository has grown much since. Seen at first sight on 2026-12-28: the compositor's check is one file of 34,368 lines; the compositor's README has 311 KB, the list of changes 242 KB, the plan 145 KB, and the page on the checks 110 KB, which is more than an agent can read before it starts.

Wanted is what helps the next person or agent find a thing, change it in one place and run only what it touches. Not wanted is a change for tidiness alone: every branch in flight pays for a move.

## Done when

- [ ] A ranked list of what is out of place, each with its evidence, its cost and which branches in flight it would disturb, read and judged by the coordinator
- [ ] The accepted stages that disturb no branch are on main, with the same checks and the same counts before and after
- [ ] Each accepted stage that has to wait has a task that says what it waits for

## Log

- 2026-12-28T01:20Z started
- 2026-12-28T01:31Z started
- 2026-12-28T01:31Z Organization review begun: read the brief, the last review (T123), now measuring large files and pages.
