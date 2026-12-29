---
id: T2480
title: Checks: what the lint of an image asks of a unit is asked of the sources too, in seconds
status: queued
owner: os-coordinator
area: os
created: 2026-12-28
updated: 2026-12-28T21:15Z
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
