---
id: T1209
title: Files — Check which window answers a request to open a folder
status: in-progress
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T03:53Z
parent: T856
---

## Goal

An Open request asks for a particular folder. Kit T820 now lets Files say which window should come forward, or decline a request. Files queues some visits for later. A transfer window or Save dialog can be the last window used.

Trace the actual answer for an accepted, refused or cancelled request with the current browser. Check how to keep a second window from taking focus when a folder visit is still being checked. T1035 covered which windows exist.

## Done when

- [ ] Exercise the actual Files and Kit launch callbacks using generated names. Include a valid request, the same folder again, an unreadable or absent folder, Close and sign-out with a visit queued. Distinguish a returned answer from a measured focus change.
- [ ] Report whether the current single-window app needs a correction and what T856 and the chooser need before several windows ship. Keep the 500 ms fallback, later launches and explicit cancellation distinct. No design changes.

## Log

- 2026-12-24T03:50Z started
- 2026-12-24T03:50Z Tracing the returned Open answer from Kit dispatch through the Files visit queue. I will replay delayed reads, refusals, close and shutdown with generated folders, keeping host calls separate from actual focus.
- 2026-12-24T03:51Z The Files onLaunch handler returns nothing after adding a request to its queue. Kit takes that as a default window choice, before Files can report an unsuccessful visit. The native last-used choice excludes dialogs attached to a different program. Checking the explicit and inferred window paths independently.
- 2026-12-24T03:53Z The 14-case replay confirmed that every Files Open answered without a target while the first check was held. Close, local navigation and sign-out dropped queued work. A later request opened its own folder. A missing target followed by a valid one also advanced correctly.
  - The real Kit JavaScript answerer selected the generated Save or transfer root when it appeared in the two turns before dispatch, even for a missing target. No actual focus was measured.
