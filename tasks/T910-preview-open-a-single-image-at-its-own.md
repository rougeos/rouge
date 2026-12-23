---
id: T910
title: Preview — Open a single image at its own size in a real window
status: in-progress
owner: t643-preview-window
area: apps
created: 2026-12-23
updated: 2026-12-23T16:21Z
parent: T643
---

## Goal

Connect the T849 viewer to the T668 window contract for one image. Use a supplied local test document in a private session. The owner chose one point per image pixel. Keep the reviewed T643 preview intact.

Use the first available dimensions, respect screen limits and the minimum, and keep a shown window stable if decoding takes longer than the Kit budget. Check what viewport dimensions and document details are available from Kit. Route gaps to their owners.

Keep document registration out until D239 is enforced. T685 covers a second document and PDF opening. T844 covers the real grant.

## Done when

- [ ] Exercise opening a small, ordinary and oversized image at both display scales. Record the first frame size, the content size and the behavior if dimensions arrive late.
- [ ] Check the first-document path, resizing and closing against the reviewed viewer. Record any missing public Kit support, the remaining installed checks and the two Linux results before landing.

## Log

- 2026-12-23T16:20Z started: Reviewing the published T668 sizing contract against T849 for one image. Keep PDF, second-document behavior, registration and the existing sample separate.
- 2026-12-23T16:21Z Filed Kit T912. Preview receives original dimensions with decoded pixels, which can take longer than T668’s 150 ms limit. Continue with a fast result and verify that a late result leaves a shown window alone. T865 tracks the measured viewport.
- 2026-12-23T16:21Z Confirmed T668 on 46d500b7d. Window accepts the original image size in points and isProportional. Kit owns the frame, minimum, room and 150 ms limit. T865 useViewSize is on the separate fcc9e3bc7 candidate.
  - The public picture reader supplies upright dimensions only with the decoded picture. Reported the need for an earlier read-only facts call to Apps, as T668 section 6 anticipated. Trying a private generated first-result path with the real viewer.
