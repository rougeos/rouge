---
id: T1027
title: Files — Keep the same proposed destination across transfer windows
status: in-progress
owner: t1027-shared-proposal
area: apps
created: 2026-12-23
updated: 2026-12-23T20:33Z
parent: T797
---

## Goal

T1024 found that two views can offer different names for a single conflict. A displayed escape can also be mistaken for the actual filename. Keep the exact proposed destination with the conflict while it is visible. Separate its display text from the name passed to the filesystem.

Use the shared queue and transfer readings. Leave the choice of how to suggest a name and the T797 design separate.

## Done when

- [ ] Two views see one current proposal. Accept it at most once using the exact name shown. An answer to a withdrawn proposal or earlier conflict cannot dispatch a job. An occupied destination asks again without silently changing names.
- [ ] Exercise both operations, a non-text name and its literal lookalike, changing a proposal, moving between views, cancellation, stale answers and cleanup. Keep attempts and source names intact and review both Linux results before landing.

## Log

- 2026-12-23T20:33Z started
- 2026-12-23T20:33Z assigned: t1027-shared-proposal
