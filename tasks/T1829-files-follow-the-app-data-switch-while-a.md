---
id: T1829
title: Files — Follow the app data switch while a folder is open
status: done
owner: Files actions agent
area: apps
created: 2026-12-26
updated: 2026-12-26T23:03Z
parent: T771
---

## Goal

OS T1607 needs to know what Files does if the person can no longer edit their own app data. Review existing Files actions and the T771 design against D525, D534 and D535.

Trace two open views when the switch changes or the account list disappears. Keep recovery copies and the separate Move to Trash choice distinct from editing an app’s files. Use source and invented examples only. Leave the actual app, service and preview untouched.

## Done when

- [x] Map the available actions, shortcuts and pending confirmations to the actual Files code or design. Distinguish what exists from what is planned.
- [x] Show how two views respond to turning edits off, losing the reading, and removing or replacing the installation. Include an already authorized recovery copy. Flag any unsettled behavior separately.
- [x] Give Apps a short recommendation for OS and Kit on the information Files needs, with source references and a concrete failure case. Do not design a new service or change an owner decision.

## Log

- 2026-12-26T22:59Z started
- 2026-12-26T23:00Z Reviewed D520, D525, D534, D535, T1607 and the account list agreement with main 96ca5acbad and the separate T771 design b731d06e7. Main has no Apps location or app-data editor in the Files window. Its removal controller can only keep data with the real sender.
  - The design uses a selected-app menu, Open and Move to Trash shortcuts and an app-specific Show App Data warning. Only generated folders open. History remembers the path and app ID, insufficient after a replacement with the same ID.
- 2026-12-26T23:00Z checked: Map the available actions, shortcuts and pending confirmations to the actual Files code or design. Distinguish what exists from what is planned.
- 2026-12-26T23:02Z A concrete preview trace is Show App Data for Notes, Back, Remove App Only, then Forward. The generated replacement still has data and the path remains in Forward. The history visit carries no installation identity or fresh warning. This was a source trace only.
  - Separately, an edit begun in one window must not resume after off, missing, then on in another. A current true value alone would revive the old handler. A confirmed copy already reading the original needs no edit permission.
- 2026-12-26T23:02Z checked: Show how two views respond to turning edits off, losing the reading, and removing or replacing the installation. Include an already authorized recovery copy. Flag any unsettled behavior separately.
- 2026-12-26T23:02Z Read-only review and references in build/t1829/review.md. Use the current own-account flag separately from who may change it and the T770/T1331 installation association. Follow each affected list replacement even when the target revision is unchanged. Keep an outgoing D535 copy on the original file.
  - T1607 still needs to say where revocation takes effect for an edit already dispatched. No service, account, app, build or preview ran.
- 2026-12-26T23:02Z checked: Give Apps a short recommendation for OS and Kit on the information Files needs, with source references and a concrete failure case. Do not design a new service or change an owner decision.
- 2026-12-26T23:03Z I checked b731d06e7. A history step directly restores the path while the current app lookup needs only the ID and saved data. The generated Keep and Reinstall actions replace the record. Sent OS and Kit the open-window requirements and asked where an edit already sent takes effect.
- 2026-12-26T23:03Z done

## Result

Files should retire edits in all windows on loss of the current permission, including pending callbacks. Keep authorized recovery copies on their original open files. Ask again when the app record changes.

This was a source review. T1607, T770 and T1331 still need the actual services and T771 is a sample.
