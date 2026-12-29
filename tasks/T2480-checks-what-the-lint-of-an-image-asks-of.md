---
id: T2480
title: Checks: what the lint of an image asks of a unit is asked of the sources too, in seconds
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-28
updated: 2026-12-29T15:39Z
parent: T2107
---

## Goal

On 2026-12-28 the whole run of a joint branch was red after 50 minutes, because two new units lacked a line that our own check wants, and two names were not on the reserved list.

The check reads the finished image. The branch's own runs had left that part out, and the check of the sources does not know these rules. So nobody was told before.

Most of these rules need nothing but the unit's text.

## Done when

- [ ] The rules of service-check that need only the unit's text and the list of reserved names run in check-sources, on every unit under os/
- [ ] Seen red with the two units that were red in the image's lint on 2026-12-28, as they were then
- [ ] It takes a few seconds

## Log

- 2026-12-29T10:32Z started
- 2026-12-29T10:43Z The source check now reads every rouge-* unit under os/, desktop/ and hardware/ by the image lint's own functions, in under a second on the Mac.
- 2026-12-29T10:43Z Tried on the tree of the red run: the two units and the two unreserved names are named (4 faults), where the old check passed.
- 2026-12-29T10:46Z Committed on its work branch, not pushed; waiting for the coordinator to read it.
- 2026-12-29T10:56Z Read and merged into image 26's branch, on the Mac so far: the check of the sources now reads every unit of ours as the image's lint reads it.
- 2026-12-29T15:39Z Built and in image 28, whose full run is going. It closes when that image is on main.
