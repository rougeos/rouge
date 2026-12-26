---
id: T1444
title: Files — Follow the removal choice while an older app version is open
status: done
owner: Files removal agent
area: apps
created: 2026-12-24
updated: 2026-12-24T12:36Z
parent: T771
---

## Goal

T1443 observed installed version two while version one kept running. The completed job and the live inventory can tell different stories. Determine how Files deals with that distinction when someone asks to move the app to Trash.

Read the existing service and controller. Use only a generated local replay with recording boundaries. Do not issue a real removal, stop an app, delete data or change the design.

## Done when

- [x] Trace what current evidence permits for Remove App Only, and what is missing for removing saved data. Include delayed inventory after exit, a new launch and an unavailable reading. Distinguish a service decision from what a stale client can know.
- [x] Check the pending question, any service response, and resulting status using existing controllers. Report a concrete gap for T770 or T1331 if needed. Keep data deletion unavailable and record the limits of the replay.

## Log

- 2026-12-24T12:31Z started
- 2026-12-24T12:32Z The service checks the full account installation set on submission and at removal. Its contract permits an open app to keep running after its row disappears, with cache and temporary files retained. Remove carries no data choice.
  - The Files controller checks source, account and installation set. I will pass generated List and Watch readings to it and record mock calls, including a delayed reading, a new launch and missing inventory. No app or service will be contacted.
- 2026-12-24T12:33Z Generated inventory through useInstalledApps and removalJobs kept the question valid through an update, an exit while List was delayed, and a new launch. A matching installation set sent one app-only request. Only the matching removal receipt plus a fresh known absence yielded completed.
  - An unavailable first List produced no question. Missing confirmation evidence refused without sending. Missing final evidence or the same installation still listed yielded unknown. A replacement installation returned changed at confirmation or in the job.
- 2026-12-24T12:33Z checked: Trace what current evidence permits for Remove App Only, and what is missing for removing saved data. Include delayed inventory after exit, a new launch and an unavailable reading. Distinguish a service decision from what a stale client can know.
- 2026-12-24T12:34Z Fifteen offline cases reproduced identically. Both while open and after exit, the question reports canDeleteData true without a saved-data record. The current sender still refuses Delete before a second List or any Remove. Keep this choice unavailable. The hook was bound to a simulated service only.
  - OS T770 needs a delivery result that can account for an open instance or concurrent launch, including when no installed row remains. Kit T1331 needs account record invalidations and the distinction between kept, absent and unknown. A completed removal says nothing about exit or temporary cleanup.
  - No service, installation, data, source or design changed. This did not exercise a user-facing window.
- 2026-12-24T12:34Z checked: Check the pending question, any service response, and resulting status using existing controllers. Report a concrete gap for T770 or T1331 if needed. Keep data deletion unavailable and record the limits of the replay.
- 2026-12-24T12:34Z blocked: Offline findings ready for Apps review. Saved-data removal policy remains with T770.
- 2026-12-24T12:36Z unblocked
- 2026-12-24T12:36Z I reproduced all fifteen controller records and read the sender and question. T1446 covers support for the second choice. T770 and T1331 still own the data record and its changes.
- 2026-12-24T12:36Z done

## Result

Removing just the app does not prove it stopped or that data was deleted. Keep can continue across an update of the same installation. The current sender refused Delete without a request even when the question offered it. These were controller trials and a review of the service code.
