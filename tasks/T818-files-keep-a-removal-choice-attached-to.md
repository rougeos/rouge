---
id: T818
title: Files — Keep a removal choice attached to the app that was confirmed
status: done
owner: Files actions agent
area: apps
created: 2026-12-23
updated: 2026-12-23T12:51Z
parent: T771
---

## Goal

Before the live app list is used in T771, check that a removal prompt can never follow a changing selection, publisher or replacement installation. Unknown data size must still allow keeping saved work. A built-in app is never a removable app.

Use generated records and a controlled recipient only. T770 and T807 own removal. Do not introduce a separate uninstall path or change the design round.

## Done when

- [x] Check keep, explicit removal of data, cancel, an unknown size, no saved data, built-in and already removed apps. Confirm that changing the selection or replacing the installation cannot reuse a previous choice.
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
- 2026-12-23T12:46Z OS proposed the original install time in the second stage of T807. Compare it as well as ID, source and location on removal. Testing unrecorded installs and a same-second reinstall before using it to distinguish installations.
- 2026-12-23T12:46Z unblocked: Comparing the proposed install time for ordinary updates, installs one second apart, unrecorded installs and same-second replacements.
- 2026-12-23T12:47Z The seconds-based proposal passed 11 generated checks. A different recorded second, earlier or later, dismissed the observed question and returned Changed on delayed delivery. A new build at the original second was accepted.
  - An unobserved same-second reinstall was accepted too. Explicitly unrecorded installs compared only the three original fields. For those, a source change was refused, but another unrecorded installation at the same source was indistinguishable. No permission inferred from a missing time.
- 2026-12-23T12:47Z blocked: The seconds test leaves same-second and unrecorded reinstalls indistinguishable. Waiting for OS confirmation of the comparison for those cases.
- 2026-12-23T12:48Z unblocked: OS confirms the new per-installation opaque ID remains through updates. The installation date is for display only. Unrecorded installs only support keeping data.
- 2026-12-23T12:48Z All 11 final generated checks passed with the opaque installation ID in 95 ms. Reinstallation in the same second and losing a previously recorded ID both stop either old choice. A different build still works when its installation ID is unchanged. The date is never sent.
  - An explicitly unrecorded installation only allows removing the program while keeping its data. Deleting the data was rejected before delivery and independently by the controlled recipient. Missing or contradictory evidence never starts a question. Exact service errors and installed behavior await stage B of T807.
- 2026-12-23T12:48Z checked: Check keep, explicit removal of data, cancel, an unknown size, no saved data, built-in and already removed apps. Confirm that changing the selection or replacing the installation cannot reuse a previous choice.
- 2026-12-23T12:51Z done

## Result

Recorded the agreed handoff in 782cdf873. Eleven generated cases passed, including a reinstall in the same second. A confirmed request checks the app ID, source, location and installation ID. An app with no installation record can only be removed while keeping its data.

This was an isolated trial. T771 and T770 still need the live service in the second stage of T807.
