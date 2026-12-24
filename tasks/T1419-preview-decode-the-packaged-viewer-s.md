---
id: T1419
title: Preview — Decode the packaged viewer’s first JPEG and PNG on the arm64 test image
status: queued
owner: Preview image agent
area: apps
created: 2026-12-24
updated: 2026-12-24T11:38Z
parent: T103
---

## Goal

T1417 has a reproducible candidate and gets a controlled PNG response. Use the real picture helper and both decoders supplied by the disposable arm64 TEST image, with the package’s existing controller and generated pictures. Keep this a guest trial only, with no registration as a default or live desktop.

## Done when

- [ ] Identify the exact image, package, Kit runtime and file types. Observe the first image, size and cleanup for JPEG and PNG through the real helper if possible. Separate a test host from a live viewer and a temporary runtime from the stock extension.
- [ ] Review the records and time to the first image, report any missing dependency to T1017 and stop the guest. Leave user documents, registered defaults and the installed grant trial alone.
