---
id: T1458
title: Files — Open two generated documents in the chosen viewer on arm64
status: in-progress
owner: Files Open agent
area: apps
created: 2026-12-24
updated: 2026-12-24T13:02Z
parent: T644
---

## Goal

Follow T1454 past a saved viewer choice. Use the Files selection controller and the installed Kit route with two generated documents in a private test account. Check what the chosen test app actually receives.

## Done when

- [ ] Check a live group once in order and compare with the request and the selected default. If the installed service cannot reach an isolated test handler, record the first missing step and leave the handoff unproven.
- [ ] Keep the entire trial inside one bounded disposable guest with only generated files, test handlers and private preferences. No desktop changes, real viewers, extra permissions or network.

## Log

- 2026-12-24T13:01Z started
- 2026-12-24T13:02Z Kit gives one %F program both document paths in order through the signed-in account’s service manager. The installed native launcher and group API match main at 440823212.
  - I will restore the same private default fixture used in T1454 and let the chosen generated handler verify exactly which two paths and bytes it received. The unchosen handler also records any invocation.
