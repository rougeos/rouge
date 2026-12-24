---
id: T1327
title: Files — Switch an app between installed and retained data while the list is open
status: in-progress
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-24T08:04Z
parent: T771
---

## Goal

An app can finish removal in Files or the Store while its old launcher is still on screen. A reinstall can happen while the retained row is still visible. Compare what Files knows from each reader with the three states OS outlined in T770.

Try both orders with the current controllers and separate generated records. Keep the existing design, removal policy and app permissions unchanged. Determine what the public Kit reader must expose before wiring the list.

## Done when

- [ ] Exercise the actual launch and removal controllers against delayed desktop listings, known retained data, gone and unknown data, an incomplete account list and a same-build reinstall. Follow queued interactions and any in-progress replies. No real app starts or changes.
- [ ] Show which facts prevent a stale launch, reinstall, recovery or removal action. Compare a generated candidate with the available reader. Give the smallest missing interface and tests to Kit and OS. Separate this from T1152 and the recovery policy in T1155.

## Log

- 2026-12-24T08:00Z started
- 2026-12-24T08:01Z T770 plans separate records for installed, removed with data kept, and gone. The current Files controller watches desktop names. Its removal session reads List on demand and follows the job independently. I will vary their delivery order and track stale presses, confirmations and replies using generated records.
- 2026-12-24T08:04Z Mounted Files and Store on the reviewed sources with a generated transport. The unchanged desktop row sent a launch after either app completed removal. When desktop disappearance arrived first, neither stale press submitted.
  - A same-build reinstall blocked the old confirmation. A fresh question required another deliberate confirmation. Separately, a rejected stale selection for one app retired the current question for an unrelated app. Checking a narrow guard in scratch.
