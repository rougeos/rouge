---
id: T1836
title: Onboarding — Pass reviewed computer choices to the first account step
status: queued
owner: Setup handoff agent
area: apps
created: 2026-12-26
updated: 2026-12-26T23:08Z
parent: T497
---

## Goal

Try the boundary between the T1823 setup choices and Kit’s T1817 first account stand-in at 258f2c9fe. Use an isolated controller with generated inputs to find out when a person can proceed. A partial edit or a changed answer must still get a review.

Use the in-memory stand-in only. Keep the registered preview, services and real accounts untouched. Follow D528 and keep all personal setup until the signed-in session.

## Done when

- [ ] Compare a complete review with an incomplete edit, a change before proceeding, and returning to a page while confirmation is under way. Record operation names and counts only. Check for unrequested submissions.
- [ ] Show how the caller distinguishes a lost confirmation, an unfinished sign-in and a signed-in session. Supply a repeatable private example, its limits and any mismatch with T1782 or T1817.
