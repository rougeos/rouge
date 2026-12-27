---
id: T2104
title: Bump variants/apple/biometrics.bst pin to pick up latest os/peer hardening
status: queued
owner: mac-coordinator
area: mac
created: 2026-12-27
updated: 2026-12-27T15:07Z
---

## Goal

Found during T2101 weekly organization review: os/elements/variants/apple/biometrics.bst is pinned at 350a5d2469e70f, behind 9 newer commits in its path dependency os/peer on main (including 90eb1e44b sandboxed-caller mount check, 2ddb7ea53 locked memory for secrets, and 6ce282dd7 review repairs).

Track biometrics.bst forward via os/tools/bst source track, verify cargo tests and warm Apple variant CI, and land on main.

## Done when

- [ ] Bump os/elements/variants/apple/biometrics.bst ref to pick up latest os/peer hardening commits and pass local + warm Apple variant CI
- [ ] Verify rouge-apple-biometrics Varlink status and unit health on bare-metal M1
