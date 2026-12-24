---
id: T1229
title: Files — Keep the same window identity from the first frame through restore
status: in-progress
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-24T04:42Z
parent: T1113
---

## Goal

Kit’s revised proposal in T426 takes the window ID from the first picture. In T1214 the first visible frame has no ID until the saved row arrives. Compare the real Files paths with the accepted proposal in 63ba445ed before the platform work starts.

Check a fresh visible start, explicit Open, background activation, a failed first visit, reopening after Close and a named restore. Only the specified windows may return. Keep the proposal separate from the current public API.

## Done when

- [ ] Exercise the actual mounted browser in a bounded scratch trial. Record the identity seen at each commit and what reaches the database. Include rejection and a stale or absent restore key. Keep keys and paths out of reports.
- [ ] Test a minimal candidate for stable first-frame identity if a gap exists. Check for abandoned rows, preserve deliberate close and refused launches, and send the evidence to Kit before changing production code.

## Log

- 2026-12-24T04:42Z started
