---
id: T1846
title: Files — Keep a visible folder link usable across two refreshes
status: queued
owner: Files navigation agent
area: apps
created: 2026-12-26
updated: 2026-12-26T23:34Z
parent: T943
---

## Goal

A visible link can stay disabled in Open and Save when two folder refreshes overlap the lookup. T1842 reproduced this with an unchanged listing and one report of the visible rows.

Take the reviewed fix through the existing Files checks. Wait for an outstanding refresh at each of the two checks. Reject changed or canceled readings and keep exactly one link lookup. Leave the design, launcher and timeouts alone.

## Done when

- [ ] Make a signed work branch with only the folder cache change and the navigation regression. Confirm the old failure on the parent and both unchanged and changed readings after the fix. Report strict types, focused checks and platform skips.
- [ ] Compare the two files with the combined branch. Read both Linux results for the original and new link tests, then check the landed files on main.
