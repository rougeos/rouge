---
id: T910
title: Preview — Open a single image at its own size in a real window
status: in-progress
owner: t643-preview-window
area: apps
created: 2026-12-23
updated: 2026-12-23T16:36Z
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
- 2026-12-23T16:24Z Typechecked a private T849 viewer trial with the T668 window and T865 view-size candidate. In a generated host, the real Kit reconciler sent the same proportional 320 × 200, 864 × 540 and 6000 × 4000 point requests at scales 1 and 2.
  - A simulated layout at 155 ms interrupted an outstanding decode and started another. Holding that initial request through layout corrected the duplicate. Four resize notices produced one settled request. A close during decoding released the delayed picture and file.
  - The actual first frame, screen bounds and the image helper were not measured. T668 ignores a late size. A public facts-only read remains needed for early dimensions. No live launch or registration.
- 2026-12-23T16:25Z blocked: Waiting for Kit T912 early upright dimensions, T865 viewport support with T668, and Apps review of the generated trial. The two platform checks and installed handoff remain open.
- 2026-12-23T16:25Z Reviewed the scratch change against T849. The simulated host confirms the first size request and keeps an outstanding read alive on a late layout. The native frame sizes are still predictions. Keep this as a one-image trial until T912 can supply early dimensions and T865 supplies the measured viewport.
- 2026-12-23T16:25Z blocked: Waiting on T912 for early image dimensions and the combined T865 and T668 build. Real first-frame checks on both architectures and the installed read-only handoff T844 remain open.
- 2026-12-23T16:32Z Kit assigned T912. First investigate an early size from the same read. If that path is unavailable, measure a separate facts request against the first-window budget.
- 2026-12-23T16:33Z unblocked
- 2026-12-23T16:33Z Kit proposes an optional onFacts callback before the same picture request finishes. Try that in the single-image trial. Keep the first decode alive across the first layout and ignore stale facts.
- 2026-12-23T16:33Z Read T912’s optional onFacts proposal. T668 records a new content size while loading and keeps the original 150 ms timer. A later size cannot change an already sized window.
  - Trying the same generated host with cached and delayed callbacks. Keep the first decode alive through facts and layout and treat those dimensions as a sizing hint only.
- 2026-12-23T16:36Z The isolated T912 callback declaration and generated host passed the scoped typecheck and one-read trial at both scales. Facts while loading, synchronous cache hits and a fallback before facts did not restart the reader. Superseded and closed requests discarded late data.
  - At 2× a generated 6000 × 4000 image supplied 1620 × 1080 for a simulated 2304 × 1536 drawing area. A hypothetical correct opening hint used one read at target detail. Comparing a settled refinement before recommending either.
