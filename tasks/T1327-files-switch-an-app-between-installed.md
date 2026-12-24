---
id: T1327
title: Files — Switch an app between installed and retained data while the list is open
status: in-progress
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-24T08:00Z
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
