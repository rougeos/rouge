---
id: T470
title: Narrow /dev/sep-bio enroll/delete permission check in rougeos/linux-apple so rouge-apple-biometrics drops CAP_SYS_ADMIN
status: queued
owner: mac-coordinator
area: mac
created: 2026-12-22
updated: 2026-12-23T07:09Z
---

## Goal

In rougeos/linux-apple (drivers/soc/apple/bio.rs), gate enroll and delete ioctls on file-descriptor / device-node permissions rather than CAP_SYS_ADMIN so rouge-apple-biometrics (UID 851, exclusive 0600 owner of /dev/sep-bio) can drop CAP_SYS_ADMIN completely in the next kernel revision.

## Done when

- [ ] Update drivers/soc/apple/bio.rs on rougeos/linux-apple (with os-coordinator pre-push reading) to remove CAP_SYS_ADMIN requirement on /dev/sep-bio enroll/delete
- [ ] Drop CapabilityBoundingSet=CAP_SYS_ADMIN and AmbientCapabilities=CAP_SYS_ADMIN from rouge-apple-biometrics.service and verify live on bare-metal M1

## Log

- 2026-12-22T12:44Z Added from T463 Round-2 review (#1941): also add a per-call byte budget on the control connection in hardware/apple/biometrics/ alongside dropping CAP_SYS_ADMIN in the next kernel revision.
- 2026-12-22T13:15Z From os-coordinator #1974 (raising priority): what CAP_SYS_ADMIN still reaches through ioctl on files the service can open is the accepted cost of holding it for T463's first landing; narrowing drivers/soc/apple/bio.rs to drop CAP_SYS_ADMIN removes that surface.
- 2026-12-23T03:46Z Drafted T470 kernel commit a2cbb3be8731 locally on rouge-apple-7.4-rev2 (unpushed, batched with T597): caught 3 duplicate bio::require_admin()? pre-checks in drivers/soc/apple/sbio.rs (bio_prepare_enrol, IOC_ENROL_START, IOC_DELETE) alongside the 3 in drivers/soc/apple/bio.rs (enrol_start, delete, delete_all); all 6 removed while leaving bio::require_admin() intact for /dev/sep-bio-rearm, /dev/sep-key, attestation, and userbag.
- 2026-12-23T07:09Z OS coordinator: the variant's update (0300da2aa: the kernel with this change, the fingerprint service without CAP_SYS_ADMIN) is read and cleared to build
  - Proof still to come on the laptop: enrolling and deleting a print as the service with no capability, and the refusal for any other user
