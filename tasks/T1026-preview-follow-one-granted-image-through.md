---
id: T1026
title: Preview — Follow one granted image through the generated viewer and the Kit picture reader
status: done
owner: Preview package agent
area: apps
created: 2026-12-23
updated: 2026-12-23T20:35Z
parent: T103
---

## Goal

T1014 reached the real viewer in the generated package. The reader then returned unsupported. T1016 adds a confined reader. Try the same entry against it and follow an open document through the viewer to the first image.

Use generated data and an isolated test host. Separate what the app does from what requires an installed runtime, real grants or the finished design.

## Done when

- [x] Check the actual generated viewer with the new reader, including early dimensions, pixel delivery, refusal and closing during a pending read. Verify the document and decoded image are released. State exactly which parts were controlled.
- [x] Compare with T1014. Identify remaining gaps for T844, T1016 and T1017. Keep any additional-document policy, design and registration separate.

## Log

- 2026-12-23T20:31Z started
- 2026-12-23T20:32Z Kit 91b50aa73 starts two sandboxed helpers for size and pixels, using a read-only descriptor. Testing the unchanged T1014 viewer entry in a freshly generated bundle. The existing T1010 assets can separately exercise a real JPEG helper outside Flatpak. No installed portal or grant test.
- 2026-12-23T20:33Z Generated the T1014 PNG package and a separate JPEG declaration with Kit 91b50aa73. Both have the same application bundle. In the controlled Flatpak path the real reader accepted early dimensions then pixels and refused a missing helper or portal. Closing before either answer or between them signaled unfinished starts and discarded delayed replies.
  - A separate direct Linux run decoded a generated JPEG with the existing T1010 helper. Repeating with native pixel registration and actual helper termination during a read.
- 2026-12-23T20:34Z Eight Linux arm64 cases passed with the generated entry and native file and pixel operations. Every document closed. Three registered images released exactly once, including one closed after registration before publication. Two image operations reached the controlled host.
  - With Flatpak presence and spawn simulated, the real Kit reader applied 320 × 200 dimensions while loading. It sent SIGTERM to pending starts on close and ignored late success. Unlike T1014 the reader itself was never replaced.
  - Separately the existing confined Linux helper decoded a generated 1200 × 900 JPEG outside Flatpak. One run reported dimensions at 31.2 ms and a 720 × 540 image operation at 38.8 ms from bundle import. Interrupting a direct read ended both helpers and closed the file. No actual window or grant.
  - T844 still needs installed grant and sibling checks. T1016 covers actual Flatpak delivery and cancellation. T1017 must supply the extension binaries. No new design, registration or additional document behavior.
- 2026-12-23T20:34Z checked: Check the actual generated viewer with the new reader, including early dimensions, pixel delivery, refusal and closing during a pending read. Verify the document and decoded image are released. State exactly which parts were controlled.
- 2026-12-23T20:34Z checked: Compare with T1014. Identify remaining gaps for T844, T1016 and T1017. Keep any additional-document policy, design and registration separate.
- 2026-12-23T20:34Z blocked: Awaiting Apps review of the controlled package evidence. Installed checks remain with T844, T1016 and T1017.
- 2026-12-23T20:35Z unblocked: Verified the 21 evidence hashes, unchanged entry and identical PNG and JPEG application bundles. Checked registration, close and release in all eight traces.
- 2026-12-23T20:35Z done

## Result

The generated viewer accepted dimensions and pixels with the new Kit reader in a controlled Flatpak path. All eight documents closed. Each of three registered images was released once.

A separate confined helper outside Flatpak decoded the generated JPEG. The test host received an image at 38.8 ms in one run. This does not measure drawing, installed grants or extension delivery.
