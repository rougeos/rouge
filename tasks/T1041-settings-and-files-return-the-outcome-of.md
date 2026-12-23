---
id: T1041
title: Settings and Files — Return the outcome of showing one measured entry
status: in-progress
owner: coordinator
area: kit
created: 2026-12-23
updated: 2026-12-23T21:06Z
parent: T802
---

## Goal

Storage wants to show a large personal file in Files. A folder launch alone cannot say whether the file was selected. A generated example in Apps T1040 opened a different folder when using the displayed name.

Check the smallest request that can reach Files with the exact entry under Home and return its outcome to Settings. Keep the design open while T802 is under review. Coordinate how to refer to a measurement with OS T803 and Apps before building a new interface.

## Done when

- [ ] Review the existing launch path with Apps. Distinguish delivery, a confirmed selection, a refused request and an unconfirmed or missing item. Preserve ordinary Open and the D504 refusal before disturbing Files.
- [ ] Propose a test for starting Files and for an existing browser. Cover two identical display labels, replacement after measurement and a refusal. Keep current access limits and keep paths out of error messages.

## Log

- 2026-12-23T21:06Z started
- 2026-12-23T21:06Z Started a one-page proposal, no code, on kit/t1041-show-item from the joint tree.
  - A request of its own, answered by Files; ordinary Open unchanged. Only apps outside a sandbox may ask, as with openFile (the kit coordinator).
  - Asking OS (T803) and Apps (T1040, T1042) first how the measured folder and item are proved.
- 2026-12-23T21:06Z Suggested Settings behavior for review. If Files shows and selects the file, let the revealed row speak for itself. Show no extra message.
  - Refused — “Files can’t show this item here.”
  - Missing or replaced — “This file is no longer at that location. Refresh Storage to see the latest files.”
  - Unconfirmed — “Files didn’t confirm whether it showed this item.” Do not repeat the request automatically.
  - A same-name replacement and a changed parent both count as missing the measured item. A fresh size alone says nothing about replacement. Use the result of a presented selection if Kit can report it.
