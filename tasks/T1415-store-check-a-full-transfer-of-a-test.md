---
id: T1415
title: Store — Check a full transfer of a test app on the arm64 image
status: in-progress
owner: Apps delivery agent
area: apps
created: 2026-12-24
updated: 2026-12-24T11:17Z
parent: T1349
---

## Goal

Run 51564225700 built both architectures. Its accounts job runs the Store trial only on x86_64. Use an independent, disposable arm64 machine for the same sequence with the image’s Store controller. Work with the OS team on the guest setup.

Only the generated test app and the local test repository belong in the trial. Keep the account, downloads and outputs separate from the owner and the other trials.

## Done when

- [ ] Verify the arm64 artifact and Store bundle from the selected build. Start from a new test account in a disposable guest. Record exactly which versions of the image, controller and driver ran.
- [ ] Install build one through the controller and check that it starts. Publish build two, update, remove and check the final inventory. Keep the results separate from the read-only and x86_64 checks. Stop the guest when finished.

## Log

- 2026-12-24T11:17Z started
- 2026-12-24T11:17Z Reviewing the selected arm64 image and existing controller trial. There are 162 GiB available on the host. I will check the disposable guest setup and shared disk before booting it.
