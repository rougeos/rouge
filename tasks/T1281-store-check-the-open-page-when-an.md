---
id: T1281
title: Store — Check the open page when an automatic update finishes
status: in-progress
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-24T06:30Z
parent: T851
---

## Goal

Watch can report a change to the selected app with no request from this Store window. The action owner in T1273 reconciles its own requests. Check what happens to an old installation, Access report and Update action after work that began elsewhere.

Use generated replies only. Keep T508 untouched. Check the risk before proposing production changes.

## Done when

- [ ] Reproduce an external update or removal with and without a visible active job. Compare a first subscription, a replacement reading, a return after disconnect and a completion while another page is open. Record which local reads and actions occur.
- [ ] Try a bounded local reread in a private comparison if needed. Preserve an unrelated page, do not repeat a write or a network Look, and keep unchanged readings quiet. Identify which service facts allow a safe correction.

## Log

- 2026-12-24T06:29Z started
- 2026-12-24T06:30Z At OS 9b99af1b5, Watch returns whole snapshots and can skip intermediate states. Completion can arrive without an observed active row. Jobs expire after ten minutes, with an exception for parts of a running group. Only active jobs are saved for restart.
  - The Store currently makes a post-job List only for a request this action owner remembers. I’m comparing other completions with the real mounted controllers and generated service replies.
