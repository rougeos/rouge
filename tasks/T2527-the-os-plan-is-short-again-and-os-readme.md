---
id: T2527
title: The OS plan is short again, and os/README.md matches the code
status: done
owner: t1389-review
area: os
created: 2026-12-29
updated: 2026-12-29T03:31Z
---

## Goal

The base system's plan is short again and true, and the README of os/ matches the code.

The weekly review (T1389) found that specs/os-plan.md grew from 30 KB to 142 KB in a week. Two of its sections still say that the session, the desktop and the quick loop are missing. Every new session of the coordinator reads it whole.

History goes: it is in the tasks, the decisions and the reports. What the plan alone says stays, or moves to the page it belongs to.

## Done when

- [x] specs/os-plan.md is under 30 KB: the order of the bricks, the state of each in one line with its tasks, what is parked and why
- [x] Every task named in the old plan is in the new one, or is done
- [x] Nothing that only the old plan said is lost: a list of what moved where
- [x] os/README.md names every folder, workflow and page of os/, and nothing that is gone

## Log

- 2026-12-29T03:27Z started
- 2026-12-29T03:30Z Two local commits on base/os-plan-short, not pushed: the plan (62bdc2dda5, 141,758 to 11,439 bytes) and os/README.md (a78628784a). Every task id of the old plan is in the new one or done on the board (checked by script). The coordinator reads them next.
- 2026-12-29T03:30Z checked: Every task named in the old plan is in the new one, or is done
- 2026-12-29T03:30Z checked: Nothing that only the old plan said is lost: a list of what moved where
- 2026-12-29T03:30Z Correction to the goal's figures, my error in the review: the old plan was 76 KB at the end of 12-24 and 142 KB before this change, not 20 KB and 164 KB (30 KB at the end of 12-21).
- 2026-12-29T03:31Z checked: specs/os-plan.md is under 30 KB: the order of the bricks, the state of each in one line with its tasks, what is parked and why
- 2026-12-29T03:31Z checked: os/README.md names every folder, workflow and page of os/, and nothing that is gone
- 2026-12-29T03:31Z Read by the coordinator, the order of the next steps put right, and on main. The plan is 12 KB.
- 2026-12-29T03:31Z done
