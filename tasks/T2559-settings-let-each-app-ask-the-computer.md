---
id: T2559
title: Settings — Let each app ask the computer to confirm your identity
status: in-progress
owner: apps-coordinator
area: apps
created: 2026-12-29
updated: 2026-12-29T07:44Z
parent: T2530
---

## Goal

In Settings let a person see and change whether an installed app can ask the computer to confirm their identity (D475). Keep the system prompt separate. The app gets only the result.

Use the current Settings layout while T372 is in review. Kit supplies the permission dialog and shared answer service in T2558.

## Done when

- [ ] Show only eligible installed apps. Distinguish an unanswered request from a refusal and from an unavailable service.
- [ ] Save through Kit with the current revision and show only confirmed results. Check app replacement, refusal and an uncertain reply.
- [ ] Verify both Linux architectures and the installed first-launch and change flow with OS and Kit.

## Log

- 2026-12-29T07:41Z started: Following the existing Settings layout for a per-app permission. Checking the installed app list, first-launch state and revision handling with Kit and OS.
- 2026-12-29T07:44Z Kit T2558 published b5daa610d8 for the dialog and answer service. Prepared the Apps branch from the desktop 70 tree plus that change. The Settings baseline passed the type check.
  - The app will use its current sidebar and section controls. One check exercises the controller with saved choices and changes to installations. A separate Linux check will exercise the switch.
