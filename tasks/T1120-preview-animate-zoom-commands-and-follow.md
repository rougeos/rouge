---
id: T1120
title: Preview — Animate zoom commands and follow two-finger gestures with Kit
status: in-progress
owner: Preview interaction agent
area: apps
created: 2026-12-23
updated: 2026-12-24T00:00Z
blocked: Waiting for Kit T1118 and its matching native module before installing the isolated canvas and reviewing motion with Apps.
parent: T643
---

## Goal

Owner, 2026-12-23, in T643

Just one thing: let's animate the zoom in/out. And make sure we properly support 2 finger zoom and 2 finger pans in the zoomed image. These should be kit primitives.

Use the shared Kit work in T1118 for toolbar and keyboard zoom, pinch and two-axis pan. Preserve the approved layout and image scale. Keep zoom responsive with the picture already on screen while a sharper copy loads.

Keep this design round on T643. The first window and launch checks can continue separately in T910 and T844.

## Done when

- [ ] Check the current viewer and sample with Kit. Give Kit a small example that starts in Fit, enters zoom, pans diagonally and zooms out. Keep the original picture point under the gesture where bounds allow.
- [ ] Connect the shared primitive to Preview. Show the motion in T643 and record the owner’s feedback before writing checks. Keep Actual Size, Fit, page controls, keyboard shortcuts and recovery usable.
- [ ] After approval check interruption, reduced motion, both axes and all edges. Count reads during a gesture. Check stale finishes and both Linux targets. Record real trackpad coverage and landing separately.

## Log

- 2026-12-23T23:56Z started
- 2026-12-23T23:57Z The sample and both app versions switch elements between Fit and manual zoom. Manual zoom computes a new center and scrolls after layout. Kit exposes raw zoom events and free scrolling, with the combined view still in T1118. Main hides the current image during a new read. T910 retains it only for same-image window refinement, excluding PDF. Preparing the consumer example for both paths.
- 2026-12-23T23:58Z Prepared a private call-site sketch and a centered 864 × 540 image example for Kit. The example specifies the expected pinch point, diagonal travel to the four edges, takeover during command motion, and one settled 2× detail request. PDF pages need fixed gutters and a fresh top position. The proposed interface is illustrative. No gesture implementation, live review or verification yet.
- 2026-12-23T23:59Z blocked: Waiting for the T1118 public view and sample branch before wiring the approved T643 layout. Apps has the consumer sketch for Kit review.
- 2026-12-23T23:59Z Agreed the proposed ZoomView consumer with Kit. Fit remains distinct from 100%. Small images open at 1 and an explicit Fit may enlarge them. The viewer uses the settled scale and its existing display scale for sharper pixels. A new page or document replaces the view even at the same size.
- 2026-12-23T23:59Z started
- 2026-12-23T23:59Z Kit and Apps agreed on ZoomView, its command target and settled state. Preparing isolated versions of the approved image, small image and PDF plus a larger image starting in Fit.
- 2026-12-24T00:00Z The four design-only sources use the agreed target(), zoomTo and onSettled interface. The 1440 × 900 original art starts in Fit. The small image starts at 100%. A page change mounts a fresh view, and a picture error disables scale commands without removing page navigation. No change to the registered sample or production recovery.
- 2026-12-24T00:00Z blocked: Waiting for Kit T1118 and its matching native module before installing the isolated canvas and reviewing motion with Apps.
