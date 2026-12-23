---
id: T1041
title: Settings and Files — Return the outcome of showing one measured entry
status: queued
owner: coordinator
area: kit
created: 2026-12-23
updated: 2026-12-23T21:01Z
parent: T802
---

## Goal

Storage wants to show a large personal file in Files. A folder launch alone cannot say whether the file was selected. A generated example in Apps T1040 opened a different folder when using the displayed name.

Check the smallest request that can reach Files with the exact entry under Home and return its outcome to Settings. Keep the design open while T802 is under review. Coordinate how to refer to a measurement with OS T803 and Apps before building a new interface.

## Done when

- [ ] Review the existing launch path with Apps. Distinguish delivery, a confirmed selection, a refused request and an unconfirmed or missing item. Preserve ordinary Open and the D504 refusal before disturbing Files.
- [ ] Propose a test for starting Files and for an existing browser. Cover two identical display labels, replacement after measurement and a refusal. Keep current access limits and keep paths out of error messages.
