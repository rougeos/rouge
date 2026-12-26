---
id: T1708
title: Store — Try Update Now on an automatic job in a disposable account
status: queued
owner: Store updates agent
area: apps
created: 2026-12-26
updated: 2026-12-26T15:24Z
parent: T1338
---

## Goal

T1338 lets a person take over a running update. T1332 and the controller tests used generated replies. Check what the existing system reports to Store when this happens. T1642 separately covers when automatic updates should start.

Use only a disposable TEST copy, an isolated test account, local generated apps and the supported app service. Keep the policy, scheduler, service and desktop unchanged.

## Done when

- [ ] Trace one automatic group in the test account, then ask for Update Now through the Store controller. Compare group identity and job counts, whether cancellation becomes available and how the final results appear across two readers.
- [ ] Check that only a matching manual request can be canceled. If the update wins the race or the test image cannot start the automatic group, record that gap and check the ordinary request independently.
- [ ] Record exact app, Kit and system inputs. Distinguish a controller in the guest from a packaged app. Keep a replay and stop the guest.
