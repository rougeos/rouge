---
id: T1760
title: Store — Test saved search and live inventory with the new Kit reader
status: queued
owner: Store index agent
area: apps
created: 2026-12-26
updated: 2026-12-26T19:24Z
parent: T1728
---

## Goal

Bring T1727 and T1728 onto the landed Store code from T1652. Test against the Kit reader in the second joint OS build for T1707 before the branch lands. Use a private copy and preserve the earlier controls.

Prove that a saved listing from a retired source cannot still be used. Keep the catalog parser and T508 design separate.

## Done when

- [ ] Produce a reviewable Store-only change against main and check the matching public reader. Cover the late source and open-build observations together.
- [ ] Compare old and new behavior using repeatable tests. Record the exact inputs, any remaining Linux checks and what must still be true before landing.

## Log

- 2026-12-26T19:24Z reworded the title; it was: Store — Test the saved catalog and live inventory together with the release candidate reader
