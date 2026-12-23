---
id: T713
title: Files — Open the selected document once through Kit
status: queued
owner: Preview window agent
area: apps
created: 2026-12-23
updated: 2026-12-23T10:12Z
parent: T644
---

## Goal

Turn the controller from the Open With sample into a nonvisual Files operation against Kit T625. Keep the browser intact on cancellation or failure. Use the exact Linux filename even when two labels look the same.

Work on opening once and listing compatible apps only. Changing a default, changing access to a document and the chooser design remain separate. Exercise the code with generated listings and a controlled launch. Never launch an installed viewer on the host.

## Done when

- [ ] Use the Kit API to request the default app, list choices and open once with a chosen app. Only the current request can change the result.
- [ ] Exercise duplicate clicks, selection changes, a renamed or replaced row, a missing app, unreadable preferences and cancellation before and after delivery. Do not automatically retry when delivery is uncertain.
- [ ] Check against the real Kit package. Land after the relevant Kit support and verified checks. Keep any visible interaction in T644.
