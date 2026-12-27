---
id: T1906
title: Files — Recover when a saved folder has disappeared
status: queued
owner: Files navigation agent
area: apps
created: 2026-12-27
updated: 2026-12-27T01:57Z
parent: T866
---

## Goal

On the signed test PC image, Files reopened a deleted test folder and said it was unavailable. Check which actions can take the person back to a working folder and which keep the saved visit for a temporary failure.

Use only generated folders and a recording host. Check the existing behavior before proposing changes. Keep the approved T866 design and the original location until the user chooses to leave.

## Done when

- [ ] Reopen a missing nested folder, compare temporary failure with deletion, and restore it while waiting. Follow navigation to a surviving parent and Home. Record what happens to the stored path and selection.
- [ ] Identify the smallest useful correction, if needed. Give a replay, separate existing behavior from any proposed change, and state what still needs the installed app.
