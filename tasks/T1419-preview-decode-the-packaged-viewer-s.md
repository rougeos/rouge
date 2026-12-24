---
id: T1419
title: Preview — Decode the packaged viewer’s first JPEG and PNG on the arm64 test image
status: in-progress
owner: Preview image agent
area: apps
created: 2026-12-24
updated: 2026-12-24T11:45Z
parent: T103
---

## Goal

T1417 has a reproducible candidate and gets a controlled PNG response. Use the real picture helper and both decoders supplied by the disposable arm64 TEST image, with the package’s existing controller and generated pictures. Keep this a guest trial only, with no registration as a default or live desktop.

## Done when

- [ ] Identify the exact image, package, Kit runtime and file types. Observe the first image, size and cleanup for JPEG and PNG through the real helper if possible. Separate a test host from a live viewer and a temporary runtime from the stock extension.
- [ ] Review the records and time to the first image, report any missing dependency to T1017 and stop the guest. Leave user documents, registered defaults and the installed grant trial alone.

## Log

- 2026-12-24T11:39Z started
- 2026-12-24T11:40Z The saved aarch64 package requires the T1026 fixture extension 96c357391872-26.08. The image at 0f501fc3e builds its extension from 076c9059fbde. The native module source, picture reader and CLI path and declaration readers match the candidate.
  - I will run the unmodified saved bundle at a headless host in a new account. This uses the guest’s installed helper and decoders directly. It cannot establish that the extension opens on the stock platform.
- 2026-12-24T11:45Z Verified the saved bundle ed61281241c9 and all package files against both T1417 arm64 builds. The candidate patch matches ef6a2a2bf.
  - The new test host compares each helper input to the generated file and checks the image against the native pixel ID, then checks release and closure. The two processes will use one fresh test account.
