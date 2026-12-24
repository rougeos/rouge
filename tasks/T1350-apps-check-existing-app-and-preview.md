---
id: T1350
title: Apps — Check existing app and preview readers after Kit changed the installed app record
status: done
owner: Apps review agent
area: apps
created: 2026-12-24
updated: 2026-12-24T09:13Z
parent: T118
---

## Goal

Kit added installation records and service errors for the Store, Settings and Files. The new icon reader and GTK 3 launch support affect some of the same apps. Check existing screens and pending changes for assumptions that no longer hold.

Start from the T1323 inventory and the ninth Kit build. Report precise gaps with the least change needed. Preserve the current owner previews and the open design decisions.

## Done when

- [x] Review all current app manifests and registered preview sources for hand-built installed apps, exhaustive error lists and incomplete readings. Check the affected code with the new Kit definitions and generated fixtures. Distinguish real callers, fake rows, obsolete copies and previews with another pinned Kit.
- [x] Check that app launches forward the complete environment or use Kit and identify where the same app icons are decoded at different sizes. Report measured duplication or a missing adapter with a reproducible case. Keep native launch, design approval and installed checks separate.

## Log

- 2026-12-24T09:02Z started
- 2026-12-24T09:05Z All 18 registrations, 51 entries and 387 source paths still match the T1323 inventory. The five current manifests have 61 source files. Main 63481319a and 175e31b88 have identical Apps and Kit package trees. None of the registrations is pinned to the new installation record. Checking the current controllers with generated readings and measuring the Store icon path separately.
- 2026-12-24T09:09Z Current types and 153 generated checks passed on 175e31b88. With the pending Store and Files changes, types and 178 checks passed. An older record left six values unknown. Files asked about removal only for the unambiguous complete account case among seven generated inputs. The reader handled all 23 error names and an unknown name.
- 2026-12-24T09:09Z Found no app filtering a launch environment. Kit kept both generated keys. The installed icon reader made two reads for two different sizes, one when both shared the same decode size. The Store’s catalog hook requested the same single asset twice for a visible result and open page, at targets 64 and 128. The reader was controlled, so this measures requests, not native decoding.
- 2026-12-24T09:10Z Review in build/t1350. No mandatory changes found in the current apps, pending controllers or registered preview sources. Before live wiring, T508 needs confirmed update settings and accurate errors, T771 cannot infer removal from absence and T802 must preserve unmatched storage. Files can use the existing Kit pictures map for Table. No previews opened or installed launches attempted.
- 2026-12-24T09:13Z I repeated the source inventory, both type checks and all 153 current and 178 pending cases. The 18 registrations, 51 entries and 387 app source paths matched the earlier review. Recorded integration details on T508, T771 and T802.
  - The controlled icon reads matched the report. The two catalog sizes are distinct requests and there is no measurement of native decode cost yet.
- 2026-12-24T09:13Z checked: Review all current app manifests and registered preview sources for hand-built installed apps, exhaustive error lists and incomplete readings. Check the affected code with the new Kit definitions and generated fixtures. Distinguish real callers, fake rows, obsolete copies and previews with another pinned Kit.
- 2026-12-24T09:13Z checked: Check that app launches forward the complete environment or use Kit and identify where the same app icons are decoded at different sizes. Report measured duplication or a missing adapter with a reproducible case. Keep native launch, design approval and installed checks separate.
- 2026-12-24T09:13Z done

## Result

No immediate migration required for the five current apps or the 18 preview registrations. The review identified three places where live data must replace sample assumptions. Tested the generated records, icon requests and launch environment. Native starts and preview windows were outside this check.
