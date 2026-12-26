---
id: T1314
title: Files and Store — Check simultaneous requests on the same app
status: done
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T07:40Z
parent: T771
---

## Goal

T1272 used a stand-in for delivery. Now both the Files removal recipient and Store actions can follow jobs. Compare them against one generated service when the same installation is open in both apps.

Exercise an update or removal in Store while a Files confirmation is open, the opposite order and two simultaneous requests. Use only generated inputs and simulated state in the build folder. No real app, network, service, UI or erasure.

## Done when

- [x] Reproduce the service rules for busy jobs, changed branches and a replacement installation. Count requests and applied changes separately. Report what each app can confirm and how it refreshes its view.
- [x] Distinguish two deliberate presses from an automatic retry. Include a lost answer and verify that neither app can send an erasure request. Report any disagreement with the service and what remains for the installed check.

## Log

- 2026-12-24T07:34Z started
- 2026-12-24T07:34Z The service matches the method, app and full set of installation IDs. A matching active operation returns its existing job. A different active request for that app is Busy. Admission and execution both check the installation set.
  - I will apply these rules in one in-memory fixture for the signed Files recipient and the Store actions controller, keeping submissions, jobs and applied changes separate.
- 2026-12-24T07:38Z The first 17 paired scenarios passed with the current and proposed Kit spellings. Both removal orders shared one active job. A competing update was Busy in either order. Neither app sent an automatic retry or a request to erase data.
  - The service here is a generated in-memory model. I am checking replacement while the question stays open and comparing both runs for identical traces.
- 2026-12-24T07:39Z checked: Reproduce the service rules for busy jobs, changed branches and a replacement installation. Count requests and applied changes separately. Report what each app can confirm and how it refreshes its view.
- 2026-12-24T07:39Z checked: Distinguish two deliberate presses from an automatic retry. Include a lost answer and verify that neither app can send an erasure request. Report any disagreement with the service and what remains for the installed check.
- 2026-12-24T07:39Z Both runs passed 36/36 with identical records. Per Kit spelling, 36 intended actions produced 33 submissions, 20 jobs and 17 applied changes. A second Remove admitted after completion returned unchanged while retained, then NotInstalled after pruning.
  - Reinstalling a secondary branch stopped the old choice. After a lost reply and reinstall, the affected caller reported unknown. Store inventory and a fresh Files request agreed in every case. Store receipt success alone did not establish completion.
  - Replay and limits are in build/t1314/README.md. Actual scheduling, notifications, disconnect timing and data retention still need the installed service.
- 2026-12-24T07:40Z I reran all 36 cases and compared the records byte for byte. I checked the service rules for sharing a job and refusing a conflicting request. Files can need another read after Busy if the competing change has not finished yet.
- 2026-12-24T07:40Z done

## Result

Both clients agreed with the generated service after a fresh reading. Matching removals shared an active job. No lost reply caused a second attempt. Actual scheduling and preservation of user data still need the installed service.
