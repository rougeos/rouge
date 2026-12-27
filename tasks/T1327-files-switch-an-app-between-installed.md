---
id: T1327
title: Files — Switch an app between installed and retained data while the list is open
status: done
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-24T08:11Z
parent: T771
---

## Goal

An app can finish removal in Files or the Store while its old launcher is still on screen. A reinstall can happen while the retained row is still visible. Compare what Files knows from each reader with the three states OS outlined in T770.

Try both orders with the current controllers and separate generated records. Keep the existing design, removal policy and app permissions unchanged. Determine what the public Kit reader must expose before wiring the list.

## Done when

- [x] Exercise the actual launch and removal controllers against delayed desktop listings, known retained data, gone and unknown data, an incomplete account list and a same-build reinstall. Follow queued interactions and any in-progress replies. No real app starts or changes.
- [x] Show which facts prevent a stale launch, reinstall, recovery or removal action. Compare a generated candidate with the available reader. Give the smallest missing interface and tests to Kit and OS. Separate this from T1152 and the recovery policy in T1155.

## Log

- 2026-12-24T08:00Z started
- 2026-12-24T08:01Z T770 plans separate records for installed, removed with data kept, and gone. The current Files controller watches desktop names. Its removal session reads List on demand and follows the job independently. I will vary their delivery order and track stale presses, confirmations and replies using generated records.
- 2026-12-24T08:04Z Mounted Files and Store on the reviewed sources with a generated transport. The unchanged desktop row sent a launch after either app completed removal. When desktop disappearance arrived first, neither stale press submitted.
  - A same-build reinstall blocked the old confirmation. A fresh question required another deliberate confirmation. Separately, a rejected stale selection for one app retired the current question for an unrelated app. Checking a narrow guard in scratch.
- 2026-12-24T08:06Z A delayed inventory reply could still raise the initial question after a same-build reinstall. A fresh confirmation read caught the new installation and sent nothing. If the change occurred after that read, the generated recipient rejected the old install ID.
  - The T770 comparison retired older actions and ignored a late launch reply once a new record arrived. Without a notification or fresh check, the public launcher sees only the app ID. The selection callback issue after a completed render is separate in T1329.
- 2026-12-24T08:07Z checked: Exercise the actual launch and removal controllers against delayed desktop listings, known retained data, gone and unknown data, an incomplete account list and a same-build reinstall. Follow queued interactions and any in-progress replies. No real app starts or changes.
- 2026-12-24T08:07Z Both runs passed all 23 cases with identical records. Sixteen exercise the unchanged controllers and seven include a private comparison of the proposed facts.
  - Send the coordinator the handoff for Kit and OS. Expose changes to the exact installed or kept association even when desktop text is identical, per-app rechecks and incomplete reads. Keep first-press launch immediate. Only a receiver check can bind launch to a specific installation before a delayed notice. No real service, launch, installation or saved files were used.
- 2026-12-24T08:07Z checked: Show which facts prevent a stale launch, reinstall, recovery or removal action. Compare a generated candidate with the available reader. Give the smallest missing interface and tests to Kit and OS. Separate this from T1152 and the recovery policy in T1155.
- 2026-12-24T08:07Z blocked: Awaiting Apps review and coordinator handoff to Kit and OS. Follow the separate selection correction in T1329.
- 2026-12-24T08:11Z I verified the package checksums and repeated 23 cases with identical records. Sixteen used the app controllers and seven also compared proposed T770 readings. A stale question could appear. The fresh confirmation rejected the changed installation, and the simulated recipient refused a later replacement.
  - I sent the missing notification to OS in T770 and the reader to Kit in T1331. T1329 corrects an independent selection problem. No actual launch, reinstall, copy or data removal was attempted.
- 2026-12-24T08:11Z done

## Result

Confirmed that the desktop list alone cannot distinguish the old installation from a replacement. Sent both teams the minimum information and event ordering Files needs.
