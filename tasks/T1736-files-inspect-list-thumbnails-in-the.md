---
id: T1736
title: Files — Inspect List thumbnails in the installed window
status: in-progress
owner: apps-coordinator
area: apps
created: 2026-12-26
updated: 2026-12-26T17:38Z
parent: T524
---

## Goal

T1703 followed the decoder through the mounted browser with supplied visible rows. On the first image with T524 inspect the ordinary sign-in Files window. Check what a person sees with the real display scale and visible range. Use generated pictures on a test account only.

Coordinate with the Show in Files trial on T1710 so that the same clean image and test account can serve both checks.

## Done when

- [ ] Record the image and Kit revisions. Read the window’s own evidence and inspect the picture of the List. Confirm the row height, a JPEG and a PNG in their icon slots, and a regular file icon for a broken image.
- [ ] Scroll away and back, replace a visible image and reopen Files. Compare the result to the generated originals. Record what the installed window confirms separately from T1703 timings.

## Log

- 2026-12-26T17:35Z started
- 2026-12-26T17:35Z OS has the installed Show in Files test plan. Prepare separate generated thumbnail inputs for the same test account. Build 29 lacks the T524 receiver. Build 30 is the first candidate.
- 2026-12-26T17:36Z Preparing private inputs for the installed List. The landed Files table asks for ceil(16 × display scale) pixels. I will compare generated high-contrast shapes at 16 and 32 pixels and include an invalid image plus an ordinary file for comparison.
- 2026-12-26T17:38Z Prepared 135 generated List entries and a separate replacement PNG. A local independent decoder reproduced all five picture patterns at 128, 16 and 32 pixels within one RGB value. The invalid JPEG was rejected.
  - Files uses the ordinary image glyph for a broken JPEG. Added a GIF as the unscheduled image-icon reference, next to a text control. No installed window has been exercised.
