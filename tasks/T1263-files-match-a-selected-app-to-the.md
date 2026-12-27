---
id: T1263
title: Files — Match a selected app to the installed versions before Trash
status: done
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T05:52Z
parent: T771
---

## Goal

The desktop list for launching can appear before the account inventory. Try a read-only handoff from the real Files list in T968 to the confirmation logic in T1258, using Kit T1254. Confirm only an unambiguous account app even when the two lists arrive in either order.
Use generated replies with the real readers, in a private trial. Never start, remove or erase anything. Keep the preview unchanged.

## Done when

- [x] Check a desktop alias, identical localized names, an unlisted entry, a system override and two app versions. Test a stale visible row after disappearance, reselection and a late List answer. No name, icon, folder or missing entry can stand for an installation.
- [x] Pass a current selection with verified identity to the existing removal model. Show whether a second branch arriving during confirmation correctly retires it. Document missing evidence for the live path and report minimal changes to the appropriate layer.

## Log

- 2026-12-24T05:49Z started
- 2026-12-24T05:49Z T968 supplies only visible canonical desktop IDs, labels, icon hints and the system flag. Its launch path checks the current source snapshot and row object immediately. T1258 accepts the exact account installation set but sees no desktop changes unless someone observes them. I’ll compare a render-only join with synchronous invalidation.
- 2026-12-24T05:51Z The generated desktop source gave seven named IDs, six canonical IDs and five visible rows. Only one matched an eligible account record. Labels and icons were identical on two rows. A desktop alias, hidden entry, extra launcher, image and account override could not authorize the question.
  - A disappearance and immediate return in one render left a question open in a render-only comparison. A fresh selection of the same ID accepted a delayed List if only the final ID was compared. Invalidating on the source notification and at each selection change closed both holes in the private adapter.
- 2026-12-24T05:52Z The final replay made 26 List calls on a private fake socket. A held List over a disappearance and return was ignored. A new branch closed both callbacks. Replacing a branch did too, while a build change alone kept the question. Both fresh choices reached a local recorder with the full two-installation set. The recorder refused them. No real action ran.
  - Reuse T968’s current row check and subscription plus T1258’s existing selection invalidation and List tickets. A desktop ID only locates a record. It does not prove the package’s origin. T770 still owns the saved-data association and delivery checks. Evidence and replay are in build/t1263/README.md and bash build/t1263/replay.
- 2026-12-24T05:52Z checked: Check a desktop alias, identical localized names, an unlisted entry, a system override and two app versions. Test a stale visible row after disappearance, reselection and a late List answer. No name, icon, folder or missing entry can stand for an installation.
- 2026-12-24T05:52Z checked: Pass a current selection with verified identity to the existing removal model. Show whether a second branch arriving during confirmation correctly retires it. Document missing evidence for the live path and report minimal changes to the appropriate layer.
- 2026-12-24T05:52Z Replayed the final controlled case with 26 List calls. Both stale confirmations reproduced on the old comparison and both closed on the first selection or source change in the revised trial.
  - Both choices reached an inert recipient once on fresh evidence. No application was started or removed. T1265 carries the controller change.
- 2026-12-24T05:52Z done

## Result

Only one of five visible rows matched a removable account app among the generated records. A return to the same app before the next render must retire the old question.
Use the canonical desktop ID to find the service record and check the current installed set. The data association and confirmation at delivery remain with T770.
