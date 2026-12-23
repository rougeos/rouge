---
id: T917
title: Files — Stop the transfer queue when the session actually ends
status: queued
owner: Files transfer agent
area: apps
created: 2026-12-23
updated: 2026-12-23T16:38Z
parent: T856
---

## Goal

In the T856 trial the Files process closed the cache while its queue could still issue work. End admissions and stop the outstanding jobs from the actual Files shutdown handler. Closing the last browser must keep work alive. Preserve a result that committed before cancellation won.

Use generated requests. Leave the visual handoff and the Quit question with T856. Do not replay work at the next start.

## Done when

- [ ] Show that closing a browser preserves transfers. End the session with queued and running work, a pending admission and a conflict. Cancel each at most once and preserve a late success. Check repeated shutdown and the current shutdown order.
- [ ] Review the change and land only after both Linux results. Leave the real desktop sign-out check with T859.
