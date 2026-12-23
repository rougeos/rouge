---
id: T818
title: Files — Keep a removal choice attached to the app that was confirmed
status: in-progress
owner: Files actions agent
area: apps
created: 2026-12-23
updated: 2026-12-23T12:44Z
blocked: The controlled trial confirmed the limitation. The same ID, source and location can refer to a fresh install with new data. Asked T770 for a check that stays stable across updates and changes on reinstall. The design remains available with generated records.
parent: T771
---

## Goal

Before the live app list is used in T771, check that a removal prompt can never follow a changing selection, publisher or replacement installation. Unknown data size must still allow keeping saved work. A built-in app is never a removable app.

Use generated records and a controlled recipient only. T770 and T807 own removal. Do not introduce a separate uninstall path or change the design round.

## Done when

- [ ] Check keep, explicit removal of data, cancel, an unknown size, no saved data, built-in and already removed apps. Confirm that changing the selection or replacing the installation cannot reuse a previous choice.
- [x] Convey the required identity and refusal cases to OS and Kit. Confirm one request at most, no retry after uncertain delivery and an unchanged original after cancel. Hand off any missing platform capability before live integration.

## Log

- 2026-12-23T12:42Z Asked OS and Kit how to reject an outdated choice when an installation changes under the same app ID. A displayed size or ID alone is not evidence of the original installation.
- 2026-12-23T12:42Z OS agreed to compare ID, installation source and place. A change refuses removal. Files reads the inventory again and asks from scratch. An ordinary update from the same source keeps its identity.
  - An image copy cannot be removed. Removing an account update would bring back the system copy and needs its own wording. Do not offer a regular uninstall for it.
- 2026-12-23T12:42Z started: Checking which identity and data-state facts Files can confirm before handoff. Generated records and a controlled recipient only. The active design stays separate.
- 2026-12-23T12:43Z D520 requires an explicit keep or delete choice. D403 distinguishes the image copy that would return if an account update were removed. No generic removal for either image case.
  - OS confirms the service compares List id, source and place. A same-source update alone is allowed. Remove is a later service step and there are no Kit removal types yet. Keeping this experiment untracked and separate from T771.
- 2026-12-23T12:44Z Nine generated checks passed on arm64 macOS in 82 ms. Each question holds the original id, source and place. An observed change to selection, publisher, installation, system status or data presence permanently retires that question, even after returning to the original row.
  - Both choices work with unknown size. An explicitly empty app can only send keep. Cancel and repeated confirmation left the original untouched. No generic request for a removed app, an image app or an account update over an image.
  - A delayed Changed ends the question. Read List and ask again. A lost reply stays unknown. Only one delivery occurred even after repeated confirmation and late cancellation.
- 2026-12-23T12:44Z Limit reproduced and passed to OS and Kit. A same-source update is allowed. When removal and reinstall happen entirely between readings under the same id, source and place, the controlled recipient accepts both histories identically. Files cannot promise to reject this unobserved replacement.
  - The service comparison is the agreed one. No extra installation marker or commit comparison was added. No live operation, design change or platform binding.
- 2026-12-23T12:44Z checked: Convey the required identity and refusal cases to OS and Kit. Confirm one request at most, no retry after uncertain delivery and an unchanged original after cancel. Hand off any missing platform capability before live integration.
- 2026-12-23T12:44Z blocked: Awaiting review of the unobserved same-source reinstall case. All observed changes invalidate the question. The service identity currently treats an unseen reinstall like an ordinary update.
- 2026-12-23T12:44Z blocked: The controlled trial confirmed the limitation. The same ID, source and location can refer to a fresh install with new data. Asked T770 for a check that stays stable across updates and changes on reinstall. The design remains available with generated records.
