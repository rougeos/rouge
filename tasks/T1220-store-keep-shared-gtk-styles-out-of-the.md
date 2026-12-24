---
id: T1220
title: Store — Keep shared GTK styles out of the app permission summary
status: in-progress
owner: Store access agent
area: apps
created: 2026-12-24
updated: 2026-12-24T04:21Z
parent: T508
---

## Goal

The service now includes two system appearance files among the grants for many apps. The App Store needs to omit those defaults when summarizing access while keeping the full report for inspection and comparison. T1197 identified the two exact cases.

Prepare the offered and installed data in the existing Store controller. Keep the T508 design review separate. Do not change what the OS grants or what the Kit reader returns.

## Done when

- [ ] Check the two unconditional read-only image grants. Preserve explicit requests, unknown conditions, grants from other sources, broader access and refusals. An unavailable report must remain different from a confirmed empty list.
- [ ] Compare the offered build and installation separately. Keep the original replies and T931 counts unchanged. Check the controller with both Linux targets before landing.

## Log

- 2026-12-24T04:20Z started
- 2026-12-24T04:20Z Apply the distinction from T1197 to both reports in useAppAccess on kit/t1220-access, starting at 1c040cbc1. The recorded OS responses are on main at 19d5c1992. Keep the Kit protocol, the detailed data and the T508 preview unchanged.
- 2026-12-24T04:21Z The two merged defaults are image grants for xdg-config/gtk-3.0/gtk.css and xdg-config/gtk-4.0/gtk.css with asked false, read level and no conditions. Both report kinds already pass through useReport. I will add a separate summary list there and retain each complete Kit reply for details and counts.
