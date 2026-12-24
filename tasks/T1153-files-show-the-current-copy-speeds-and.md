---
id: T1153
title: Files — Show the current copy speeds and window controls in the transfer design
status: in-progress
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-24T01:33Z
parent: T797
---

## Goal

T797 still shows active window buttons after the last browser closes. Kit now has the control in T858. The sample also computes a group speed separately from the current Files meter. In a separate design branch bring these together before the next look at T797.

Keep every transfer simulated. Preserve the choices under review, including the collapsed strip, the shared window and independent copies. Avoid changing the existing preview until review.

## Done when

- [ ] Show how the last window stays open for unresolved work. Keep the controls for returning an individual transfer to the group. Use the shared meter for the full queue and each visible group, including an empty copy.
- [ ] Keep the source name distinct from the proposed and final destinations in Keep Both. Draw the result at the usual and narrow sizes and review it in T797.
- [ ] After the owner approves, verify with the native windows and live queue under T856. Check keyboard, close and stop paths and Linux on both architectures before landing.

## Log

- 2026-12-24T01:31Z started
- 2026-12-24T01:31Z Comparing the existing simulated transfer design with the current Files queue and Kit window controls. Keeping the registered trial unchanged.
- 2026-12-24T01:33Z The design branch uses the current Files sources and the existing Kit window controls. Matched an available local host. Kit T804 needs only its progress bar source and one export in this worktree.
