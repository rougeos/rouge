---
id: T1290
title: Open With — Decline a choice if the displayed viewer has changed
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-24
updated: 2026-12-24T06:48Z
parent: T625
---

## Goal

Files T1288 checked the desktop lookup change in T1284. A fresh lookup now finds every expected viewer. A chooser already on screen can still refer to a different viewer from the one the person saw.

Give an account viewer and a system viewer the same desktop ID and different names. Open the chooser for a PNG. Remove the account export while the chooser is up. An old Open With press still supplies the ID alone. The recorded recipient was the system viewer, even after Files withdrew the desktop row.

Files T644 needs a way to tie the press to what the person saw. Keep this work separate from the folder search fix and the design round. Consider the same choice in Settings and when saving a default.

## Done when

- [ ] Exercise a replacement before the press and between the press and resolution. A stale explicit choice should neither launch a different viewer nor silently set a default for it. Keep a missing choice distinct from a refusal or an unknown result.
- [ ] Tell Apps how to refresh a changed list and require a new choice. Preserve ordinary explicit choices and documented default lookup. Check a duplicate desktop ID with a changed name and a removed unique ID.
