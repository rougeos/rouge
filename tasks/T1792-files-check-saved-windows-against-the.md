---
id: T1792
title: Files — Check saved windows against the desktop’s restore list
status: in-progress
owner: Files window agent
area: apps
created: 2026-12-26
updated: 2026-12-26T21:15Z
parent: T1678
---

## Goal

T1678 found 47 saved windows. A timeout alone could discard a window the desktop might still offer. Kit T1771 now defines which placements the desktop is holding.

Compare the new contract with the current Files database in a private trial on generated records. Keep manual recovery open in Q540. No real placement may be removed.

## Done when

- [ ] Compare known and unknown answers with an accepted but undelivered placement, a window opening or closing during the request and a new session. Distinguish what the desktop has forgotten from what Files still needs.
- [ ] Reopen the generated database and check retained rows, sidebar choices, other windows and transfer history. Give a repeatable comparison, the exact public interface tested and any missing support. Do not change recovery policy.

## Log

- 2026-12-26T21:15Z started
