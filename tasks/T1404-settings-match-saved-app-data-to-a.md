---
id: T1404
title: Settings — Match saved app data to a removal record across Files and Store
status: done
owner: Settings storage agent
area: apps
created: 2026-12-24
updated: 2026-12-24T10:53Z
parent: T1129
---

## Goal

Files will distinguish an installed app, a removal that kept data and an app that is gone using T770. Settings gets a separate measurement in T803. Establish what counts as retained when a program is absent but a folder remains, or when Files and Settings are looking at different moments.

Use T1327 and T1395 on generated records. Check what the app service needs to supply before its second storage report is built. Do not read user folders or change removal policy.

## Done when

- [x] Compare retained, erased, unrecognized and unavailable data, interrupted removal, a system copy and a replacement install. Distinguish a complete inventory from evidence that a particular app owned the data.
- [x] Report the smallest producer requirement with a repeatable example or show the existing breakdown already covers it. Keep all work private to the trial. No window, service or data format changes.

## Log

- 2026-12-24T10:47Z started
- 2026-12-24T10:48Z A complete account and image inventory proves the absence of a listed program. In T1395 every named app row with that absence is classified as retained. There is no removal or ownership evidence inside that calculation.
  - T770 records and T803 must distinguish the program state from who owns the measured data. Testing equal inputs after removal, erasure, reinstall, an interrupted job and missing records.
- 2026-12-24T10:51Z A named 25-byte row with two complete empty inventories read as retained after erasure, without a record and even with a partial report. Removing the association and reporting the 25 as unmatched kept the total intact.
  - A failed association read can leave out the row and mark detail incomplete. Checking an image fallback separately from built-in desktop apps outside the program lists.
- 2026-12-24T10:52Z checked: Compare retained, erased, unrecognized and unavailable data, interrupted removal, a system copy and a replacement install. Distinguish a complete inventory from evidence that a particular app owned the data.
- 2026-12-24T10:52Z Two private runs at d767ace13 passed 17 existing and seven new comparisons with 40 identical outputs. In 70 delivery orders the two readers could legitimately differ. Keep each report independent.
  - For 70 measured bytes the split was 30 active, 25 retained and 15 unmatched with confirmed kept ownership. With those 25 measured but unaffiliated the split was 30, 0 and 40. An interrupted association read kept 70 and the proven row without a split.
  - A named row needs a settled association in that same reading. A Flatpak image fallback counted once as active. A desktop app outside both complete Flatpak lists incorrectly read as retained if supplied by name alone. Its current ownership needs separate evidence if in scope.
- 2026-12-24T10:52Z checked: Report the smallest producer requirement with a repeatable example or show the existing breakdown already covers it. Keep all work private to the trial. No window, service or data format changes.
- 2026-12-24T10:52Z blocked: Awaiting Apps coordinator review of the private attribution comparison and handoff for T803.
- 2026-12-24T10:53Z Repeated 24 passes and compared all 40 records byte for byte. The generated 25-byte row gave the same answer after keep and after erase then recreation. A whole list alone cannot assign data to an app.
- 2026-12-24T10:53Z done

## Result

Confirmed that storage measurements need evidence of ownership alongside the app lists. Recorded the requirements on T803. The trial used generated data and unchanged Settings code.
