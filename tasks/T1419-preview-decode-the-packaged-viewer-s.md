---
id: T1419
title: Preview — Decode the packaged viewer’s first JPEG and PNG on the arm64 test image
status: done
owner: Preview image agent
area: apps
created: 2026-12-24
updated: 2026-12-24T11:47Z
parent: T103
---

## Goal

T1417 has a reproducible candidate and gets a controlled PNG response. Use the real picture helper and both decoders supplied by the disposable arm64 TEST image, with the package’s existing controller and generated pictures. Keep this a guest trial only, with no registration as a default or live desktop.

## Done when

- [x] Identify the exact image, package, Kit runtime and file types. Observe the first image, size and cleanup for JPEG and PNG through the real helper if possible. Separate a test host from a live viewer and a temporary runtime from the stock extension.
- [x] Review the records and time to the first image, report any missing dependency to T1017 and stop the guest. Leave user documents, registered defaults and the installed grant trial alone.

## Log

- 2026-12-24T11:39Z started
- 2026-12-24T11:40Z The saved aarch64 package requires the T1026 fixture extension 96c357391872-26.08. The image at 0f501fc3e builds its extension from 076c9059fbde. The native module source, picture reader and CLI path and declaration readers match the candidate.
  - I will run the unmodified saved bundle at a headless host in a new account. This uses the guest’s installed helper and decoders directly. It cannot establish that the extension opens on the stock platform.
- 2026-12-24T11:45Z Verified the saved bundle ed61281241c9 and all package files against both T1417 arm64 builds. The candidate patch matches ef6a2a2bf.
  - The new test host compares each helper input to the generated file and checks the image against the native pixel ID, then checks release and closure. The two processes will use one fresh test account.
- 2026-12-24T11:46Z In separate normal-user processes on TEST 51564225700, Node 26.15.0 and Kit 076c9059f ran the saved controller. Both helper calls per file exited 0 on the intended read-only file. Preview requested an 864×540 fit.
  - JPEG 1200×900 gave 720×540 pixels at 26.56 ms. PNG 400×200 gave 400×200 at 32.01 ms. These are single open-to-first-image operations in a headless test host.
  - Each process opened and closed once and released its one native image on simulated window close. No matching file or folder descriptor remained. The private guest stopped at 28.87 s.
- 2026-12-24T11:46Z checked: Identify the exact image, package, Kit runtime and file types. Observe the first image, size and cleanup for JPEG and PNG through the real helper if possible. Separate a test host from a live viewer and a temporary runtime from the stock extension.
- 2026-12-24T11:47Z The independent check verified the package manifest, header dimensions, helper byte counts, hashes, cleanup and stop record. The JPEG agrees with the earlier Linux decode. The PNG agrees with the generated RGB scanlines, reconstructed independently.
  - T1017 has the remaining stock Platform dependency. This trial ran outside Flatpak, with no launcher, installed grant, display, default or document portal.
- 2026-12-24T11:47Z checked: Review the records and time to the first image, report any missing dependency to T1017 and stop the guest. Leave user documents, registered defaults and the installed grant trial alone.
- 2026-12-24T11:47Z blocked: The disposable guest is stopped. Awaiting Apps coordinator review of the two decode records.
- 2026-12-24T11:47Z unblocked
- 2026-12-24T11:47Z I read the image records and repeated the comparison with the original bundle, generated PNG pixels and earlier JPEG. Both requests opened a single generated file. Each released the native image after simulated close. The private guest is stopped.
  - The first image took 88.70 ms for JPEG and 69.52 ms for PNG when measured from process start. The shorter figures start at the Open request.
- 2026-12-24T11:47Z done

## Result

Preview displayed both image resources in the headless arm64 trial using the actual OS decoders. The JPEG decoded to 720 × 540 and the PNG to 400 × 200.

The harness stood in for the window host. T1422 covers packaging for the correct extension. Installed access and actual display remain separate.
