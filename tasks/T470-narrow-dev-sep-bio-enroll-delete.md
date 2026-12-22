---
id: T470
title: Narrow /dev/sep-bio enroll/delete permission check in rougeos/linux-apple so rouge-apple-biometrics drops CAP_SYS_ADMIN
status: queued
owner: mac-coordinator
area: mac
created: 2026-12-22
updated: 2026-12-22T12:06Z
---

## Goal

In rougeos/linux-apple (drivers/soc/apple/bio.rs), gate enroll and delete ioctls on file-descriptor / device-node permissions rather than CAP_SYS_ADMIN so rouge-apple-biometrics (UID 851, exclusive 0600 owner of /dev/sep-bio) can drop CAP_SYS_ADMIN completely in the next kernel revision.

## Done when

- [ ] Update drivers/soc/apple/bio.rs on rougeos/linux-apple (with os-coordinator pre-push reading) to remove CAP_SYS_ADMIN requirement on /dev/sep-bio enroll/delete
- [ ] Drop CapabilityBoundingSet=CAP_SYS_ADMIN and AmbientCapabilities=CAP_SYS_ADMIN from rouge-apple-biometrics.service and verify live on bare-metal M1
