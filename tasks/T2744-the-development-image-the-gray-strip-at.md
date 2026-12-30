---
id: T2744
title: The development image: the gray strip at the bottom of the screen goes
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-30
updated: 2026-12-30T09:09Z
---

## Goal

The development image shows a gray bar at the bottom of the screen, "Development: open", with a button for each test app. It is from before the dock and the launcher, which do the same.

The owner remarked on a gray bar at the bottom of the M1's screen (2026-12-30); this is most likely it. It goes out of the image that a person sees.

## Done when

- [ ] A computer with the development image shows no strip, and windows and the dock use the whole height
- [ ] The strip can be brought back on one computer with one file, which the image's own test uses
- [ ] The image's test of the first windows (G7) passes on both processors, and was seen red

## Log

- 2026-12-30T07:11Z started
- 2026-12-30T07:18Z Change made on base/no-strip: the piece file is installed outside shell.d and G7 brings it back with a copy; G3 now checks that no strip runs. Source checks and the harness tests pass; a trial on a built image is next.
- 2026-12-30T09:09Z The trial on a built image ran no test: faults in the trial's own script, not in the change. G3's new check and G7 are not yet seen on an image.
- 2026-12-30T09:09Z Read and taken into image 32: the strip is no longer started. Its new check has not run on an image yet; the full run of image 32 is the proof, since the trials of its own had a fault in their script.
