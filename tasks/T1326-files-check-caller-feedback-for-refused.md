---
id: T1326
title: Files — Check caller feedback for refused folders through both launch paths
status: in-progress
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T07:58Z
parent: T632
---

## Goal

Check D504 as Kit changes how external launchers start Files in T1315. Follow Show in Files, a desktop entry and the direct bus request through the current code and the proposal.

Keep the caller that expects an answer distinct from a launcher that returns immediately. Identify where Files can still decline and what reaches the person. The installed trial belongs to OS T1325.

## Done when

- [ ] Compare current and proposed behavior for a folder in Home, a folder outside it and a mixed request. Include an existing browser and a cold start. Check that a refused request cannot change a browser.
- [ ] Give Kit and OS the smallest remaining case for a real launcher. Distinguish observations with the actual code from predictions and do not change the scope of accepted folders.

## Log

- 2026-12-24T07:58Z started
