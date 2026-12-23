---
id: T1016
title: Preview — Read an image through Kit inside a Flatpak
status: in-progress
owner: t102-quick-look
area: kit
created: 2026-12-23
updated: 2026-12-23T20:15Z
parent: T681
---

## Goal

The generated Preview entry point in T1014 uses the public picture calls. On 8297f3d5e even a PNG returns unsupported because there is no reader inside a Flatpak.

Use the confined route from T675 with the shared framework extension and one open, read-only document. Keep the public calls the same for apps.

## Done when

- [ ] Agree on the path with OS. Check dimensions and pixels, cancellation on replacement, cleanup and failure without the helper. Keep decoding confined with no network.
- [ ] Check a generated image through the packaged path on both targets. Measure time to dimensions and the first picture for T865. Track PDF and installed access separately.

## Log

- 2026-12-23T20:15Z assigned: t102-quick-look
- 2026-12-23T20:15Z Scheduled, beside T522. Pictures first (size and pixels of one read-only document); PDF waits for its programs in the extension. The path of the helper in the extension is agreed with the OS side on T1017.
- 2026-12-23T20:15Z started
