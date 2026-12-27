---
id: T2156
title: Settings and Software — Read the first start of this installation from Apps.Access
status: queued
owner: unassigned
area: kit
created: 2026-12-27
updated: 2026-12-27T18:05Z
parent: T1733
---

## Goal

With OS 0c5584913, Kit’s appsService interface test fails on Access.access_missing for answers-not-readable. The same check passes on matching main. In T2155 the Access reader returned the same value for first_start true, false and absent. Settings could then show an earlier installation’s answer.

Expose the first-start reading independently from the permission report. Keep absent or unreadable state distinct from false. A report can still be present when the first start is unknown. The OS will supply declared permission names separately. Avoid deriving them from the package report or the whole Answers vocabulary.

## Done when

- [ ] Check against OS examples and a service without these fields. Keep a valid report when first_start_missing is present and a valid first_start when the report is missing. Cover answers-not-readable and unknown future reasons.
- [ ] Tell Apps how Settings should identify a pending first start after reinstall. Check whether Answers also needs to expose asked and files through T1744. Do not equate the branch installation with the whole app folder.
