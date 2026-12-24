---
id: T1350
title: Apps — Check existing app and preview readers after Kit changed the installed app record
status: in-progress
owner: Apps review agent
area: apps
created: 2026-12-24
updated: 2026-12-24T09:05Z
parent: T118
---

## Goal

Kit added installation records and service errors for the Store, Settings and Files. The new icon reader and GTK 3 launch support affect some of the same apps. Check existing screens and pending changes for assumptions that no longer hold.

Start from the T1323 inventory and the ninth Kit build. Report precise gaps with the least change needed. Preserve the current owner previews and the open design decisions.

## Done when

- [ ] Review all current app manifests and registered preview sources for hand-built installed apps, exhaustive error lists and incomplete readings. Check the affected code with the new Kit definitions and generated fixtures. Distinguish real callers, fake rows, obsolete copies and previews with another pinned Kit.
- [ ] Check that app launches forward the complete environment or use Kit and identify where the same app icons are decoded at different sizes. Report measured duplication or a missing adapter with a reproducible case. Keep native launch, design approval and installed checks separate.

## Log

- 2026-12-24T09:02Z started
- 2026-12-24T09:05Z All 18 registrations, 51 entries and 387 source paths still match the T1323 inventory. The five current manifests have 61 source files. Main 63481319a and 175e31b88 have identical Apps and Kit package trees. None of the registrations is pinned to the new installation record. Checking the current controllers with generated readings and measuring the Store icon path separately.
