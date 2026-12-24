---
id: T1302
title: Files — Follow a confirmed app removal through its own job and inventory
status: in-progress
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T07:17Z
parent: T771
---

## Goal

T1299 tested the service contract with generated replies. Give the shared session in T1301 an optional recipient that follows the exact Remove App Only request through Kit T1254. Wait for the result and check what is installed afterwards.

Keep the recipient disconnected from the interface. Exercise it only against generated data. No real service, app changes, access to saved data or downgrade from the separate erase choice.

## Done when

- [ ] With two readers, follow one complete set of branches. Cover a job that ends before its receipt, interruption, reconnect, stale and unrelated jobs, a lost reply and a reinstall. Confirm only the exact outcome and never repeat Remove automatically.
- [ ] Check for a fresh list after the outcome, no background connection while idle, no removal for an erase choice, no action without evidence and no interference with unrelated apps. Check types, structure and the relevant tests. Verify both Linux targets before landing.

## Log

- 2026-12-24T07:17Z started
- 2026-12-24T07:17Z The service retains terminal jobs for ten minutes. Store follows the current page and its inventory. Files can open a fresh Watch after receiving a job ID and stop after reconciliation, independent of the initiating window.
