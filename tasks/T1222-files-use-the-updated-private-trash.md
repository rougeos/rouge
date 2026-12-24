---
id: T1222
title: Files — Use the updated private Trash mount and check both directories
status: in-progress
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T04:22Z
parent: T1200
---

## Goal

OS T783 moved the second account mount to /home/.volume/<uid> so that services isolated from Home cannot reach it through another path. The new layout has not shipped.

Keep one production location. A session can lack Trash, even in the new layout. Require the files and info directories before any attempt. Preserve every user-visible name and the existing unavailable result.

## Done when

- [ ] Check the production default on generated Linux accounts. Include a complete layout, each missing or wrong-kind directory and an absent mount. Verify ordinary Home stays untouched on refusal and the earlier mount is never a fallback.
- [ ] Repeat move and Put Back on generated folders, including raw names. Update the Files spec with OS T783. Check the combined change on both Linux targets before landing.

## Log

- 2026-12-24T04:21Z started
- 2026-12-24T04:21Z Use kit/t1222-trash at 1c040cbc1. T1200 currently names the earlier mount in one place. Check the path and both child directories against the update in T783.
- 2026-12-24T04:22Z Updated spec 16 with the new location, why it is under /home and how to recognize an unavailable Trash. D516 and the rule for restoring an item are unchanged.
