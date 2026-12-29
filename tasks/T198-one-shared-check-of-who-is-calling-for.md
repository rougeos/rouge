---
id: T198
title: One shared check of who is calling, for the account service, the who service and the file index
status: queued
owner: os coordinator
area: os
created: 2026-12-18
updated: 2026-12-29T19:44Z
blocked: Only one spec line and the account service's last two checks are left; both are done in T309
---

## Goal

Three services of ours now decide who is on the other end of a socket, each with its own code: the account service, the who service (T113) and the file index (T144).

Outside reviews on 2026-12-18 found different mistakes in two of the three copies (a fallback to the process number when the kernel's process handle is not available; a suffix match where an exact app id was meant; a check made after work was already done for the caller).

One shared crate, used by all three: peer credentials with a pidfd from the socket and no fallback, the cgroup rule of spec 32 section 1.1, the classes of caller (system, this user's desktop, a listed system app, everything else refused), one refusal message, and its tests.

Part of the weekly review of the OS part's organization.

## Done when

- [ ] One crate holds the peer check and the cgroup rule; the account service, the who service and the file index use it and keep no copy
- [ ] Its tests cover the cases the reviews found, and each service's own tests still pass
- [ ] Spec 32 section 1 names the crate as the one place this rule lives

## Log

- 2026-12-18T22:41Z Parked with T113: without the who service, and with the file index parked, the account service is the only one of the three in the image
- 2026-12-29T19:01Z blocked: Only one spec line and the account service's last two checks are left; both are done in T309
- 2026-12-29T19:44Z The spec line naming os/peer as the one place is on base/caller-checks (90880cfeaa).
