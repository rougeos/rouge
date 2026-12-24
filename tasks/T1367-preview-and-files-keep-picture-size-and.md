---
id: T1367
title: Preview and Files — Keep picture size and window placement with Kit step two
status: in-progress
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-24T09:32Z
parent: T1322
---

## Goal

Review all app window roots with Kit T426 at 5d01dc6e1. Preview should open at the picture’s own size under D522. A new document must never inherit the previous one’s saved window.

Keep the named Files browser restorable from the first frame as in T1322. Check transient roots and make no changes to the design.

## Done when

- [ ] Use the existing Preview screen and the Kit API to opt out of saved window placement for a new picture. Check Files with the new Kit launch behavior, identify transient roots and report any remaining changes.
- [ ] Verify the placement policy and initial size at the actual Window boundary. Check both Linux targets and the landing with Kit. Keep a full native restart and pending owner design work separate.

## Log

- 2026-12-24T09:32Z started
