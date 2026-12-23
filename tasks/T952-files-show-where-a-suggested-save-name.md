---
id: T952
title: Files — Show where a suggested Save name will go
status: in-progress
owner: Files dialogs agent
area: apps
created: 2026-12-23
updated: 2026-12-23T18:00Z
parent: T659
---

## Goal

A caller may suggest a folder or the file being saved. The person must see the complete destination before confirming. A suggestion cannot grant access or replace an edit already made in the dialog.

Try the T935 messages with the real Files controller and a generated Home. Keep the trial separate from the design round, portal registration and granting access.

## Done when

- [ ] Compare folder, file and suggested name inputs with Kit. Check missing or unreadable folders, names that are not text and suggestions outside Home. Identify any choices still open.
- [ ] Demonstrate the full destination through navigation, edits and delayed replies in two dialogs. Check replacement against the unfiltered list. A suggestion must never trigger a write.
- [ ] Report the cases to T659 and Kit with repeatable results. Leave visual review, real access and changes to the scope of Home separate.

## Log

- 2026-12-23T17:59Z started
- 2026-12-23T18:00Z Read T935 and the Kit types. A non-text file basename requires an empty field in its own folder. A Save location has to be shown in full before confirmation.
  - Neither document specifies precedence for conflicting file, folder and name values or fallback for an unavailable suggestion. Keeping these cases explicit in the trial.
- 2026-12-23T18:00Z Asked Kit how toolkits handle conflicting suggestions, a missing last component and an inaccessible location. Testing these cases separately before choosing how to combine them.
