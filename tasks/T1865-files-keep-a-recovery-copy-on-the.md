---
id: T1865
title: Files — Keep a recovery copy on the original opened source
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-27
updated: 2026-12-27T00:20Z
parent: T1155
---

## Goal

D535 lets an authorized recovery copy finish using the original open file when an app is removed or reinstalled. A request that has not opened that file needs current authorization. The app ID and the identities of the file and its folder can stay the same through a reinstall that keeps data.

In T1862 a worker waiting to open and a worker holding the checked file both showed zero bytes before progress. Canceling both stopped the authorized copy. Continuing both allowed a new lookup after a reinstall. A shared copy may have no progress report at all.

Identify how Files and Kit can tie admission to the checked file, in coordination with OS T770 and Kit T1331. The current copy accepts a directory and a name, so a prior open alone still permits a second lookup.

## Done when

- [ ] Show how the original open source can finish without reopening a name while a later attempt needs fresh confirmation. Explain the ordering between a change to the installation and an outstanding source open. Coordinate any missing service guarantee with OS.
- [ ] Check both event orders with unchanged file identities, a shared copy without progress, a collision and a late cancellation. The destination must remain exclusive. Keep user Stop independent from retirement of unopened requests and tell Apps how to use the result.

## Log

- 2026-12-27T00:20Z reworded the goal; it was:
  - D535 lets an authorized recovery copy finish using the original open file when an app is removed or reinstalled. A request that has not opened that file needs current authorization. The same installation ID on screen, filename and folder identities can outlast removal with data kept.
  - In T1862 a worker waiting to open and a worker holding the checked file both showed zero bytes before progress. Canceling both stopped the authorized copy. Continuing both allowed a new lookup after a reinstall. A shared copy may have no progress report at all.
  - Identify how Files and Kit can tie admission to the checked file, in coordination with OS T770 and Kit T1331. The current copy accepts a directory and a name, so a prior open alone still permits a second lookup.
