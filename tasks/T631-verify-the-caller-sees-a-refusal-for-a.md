---
id: T631
title: Verify the caller sees a refusal for a Files request outside Home
status: queued
owner: coordinator
area: os
created: 2026-12-23
updated: 2026-12-23T06:07Z
blocked: Coordinator: taken. It waits for the desktop pin that brings the new behaviour (T594 is not decided yet: Q505 is with the owner). G8 keeps its present check until then; the change to G8 is made with that pin's move, with the desktop coordinator saying how the caller's error is seen
parent: T594
---

## Goal

T594 changes the expected result for a folder outside Home. G8 currently expects gio open /usr to exit successfully without opening a window.

Keep the existing check until the image includes the new Kit behavior and Files declaration. Then verify the caller receives a refusal, with the Files process and view unchanged.

## Done when

- [ ] Agree with Kit how to observe the caller error, including what gio propagates.
- [ ] On the updated image verify refusal, no new window and the same process. Keep the valid Home child and saved row checks.

## Log

- 2026-12-23T06:06Z blocked: Coordinator: taken. It waits for the desktop pin that brings the new behaviour (T594 is not decided yet: Q505 is with the owner). G8 keeps its present check until then; the change to G8 is made with that pin's move, with the desktop coordinator saying how the caller's error is seen
- 2026-12-23T06:06Z assigned: coordinator
- 2026-12-23T06:06Z blocked: Coordinator: taken. It waits for the desktop pin that brings the new behaviour (T594 is not decided yet: Q505 is with the owner). G8 keeps its present check until then; the change to G8 is made with that pin's move, with the desktop coordinator saying how the caller's error is seen
- 2026-12-23T06:07Z Coordinator: taken. It waits for the desktop pin that brings the new behaviour (T594 is not decided yet: Q505 is with the owner). G8 keeps its present check until then; the change to G8 is made with that pin's move, with the desktop coordinator saying how the caller's error is seen
- 2026-12-23T06:07Z Coordinator: the apps coordinator reports T594 resolved, as relayed: the owner chose that the request returns an error the requesting app can explain. The split is confirmed: the desktop's T630 names the error and the declared Home scope, the apps' T632 adopts it, and G8 changes with the pin that brings both; if gio hides the error, G8 calls Files on the bus directly and reads the error's name, as G10 does
