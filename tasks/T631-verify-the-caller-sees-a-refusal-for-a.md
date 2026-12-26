---
id: T631
title: Verify the caller sees a refusal for a Files request outside Home
status: done
owner: coordinator
area: os
created: 2026-12-23
updated: 2026-12-25T09:29Z
parent: T594
---

## Goal

T594 changes the expected result for a folder outside Home. G8 currently expects gio open /usr to exit successfully without opening a window.

Keep the existing check until the image includes the new Kit behavior and Files declaration. Then verify the caller receives a refusal, with the Files process and view unchanged.

## Done when

- [x] Agree with Kit how to observe the caller error, including what gio propagates.
- [x] On the updated image verify refusal, no new window and the same process. Keep the valid Home child and saved row checks.

## Log

- 2026-12-23T06:06Z blocked: Coordinator: taken. It waits for the desktop pin that brings the new behaviour (T594 is not decided yet: Q505 is with the owner). G8 keeps its present check until then; the change to G8 is made with that pin's move, with the desktop coordinator saying how the caller's error is seen
- 2026-12-23T06:06Z assigned: coordinator
- 2026-12-23T06:06Z blocked: Coordinator: taken. It waits for the desktop pin that brings the new behaviour (T594 is not decided yet: Q505 is with the owner). G8 keeps its present check until then; the change to G8 is made with that pin's move, with the desktop coordinator saying how the caller's error is seen
- 2026-12-23T06:07Z Coordinator: taken. It waits for the desktop pin that brings the new behaviour (T594 is not decided yet: Q505 is with the owner). G8 keeps its present check until then; the change to G8 is made with that pin's move, with the desktop coordinator saying how the caller's error is seen
- 2026-12-23T06:07Z Coordinator: the apps coordinator reports T594 resolved, as relayed: the owner chose that the request returns an error the requesting app can explain. The split is confirmed: the desktop's T630 names the error and the declared Home scope, the apps' T632 adopts it, and G8 changes with the pin that brings both; if gio hides the error, G8 calls Files on the bus directly and reads the error's name, as G10 does
- 2026-12-23T06:09Z Coordinator: the desktop coordinator's shape for T630, accepted from the base's side: an app declares 'opensWithin: home'; a path outside the person's home is refused by the framework before anything reaches the app, with the error com.rougeos.Launch.NotInHome and no path in its text. G8 at that pin: Open file:///usr on Files' bus name answers that error, no new window, the same process; a folder in the home, through both forms of its path, opens as today
- 2026-12-23T11:45Z Coordinator: the desktop's half (T630) is on main at 91c3f27d, its run read by the desktop coordinator; Files' half (T632) lands now.
  - Both reach the image with the pin that is being held for the renderer's fix (T704, T766), expected today, so G8 changes on that same branch.
- 2026-12-25T09:29Z checked: Agree with Kit how to observe the caller error, including what gio propagates.
- 2026-12-25T09:29Z checked: On the updated image verify refusal, no new window and the same process. Keep the valid Home child and saved row checks.
- 2026-12-25T09:29Z done

## Result

Every build checks it since the desktop's fourteenth version (test G8, read again in base run 51753638440).
- A request for a folder outside Home is refused with the reason: no new window, and Files goes on in the same process.
- A folder in Home opens as before, and the saved row is kept.
