---
id: T1736
title: Files — Inspect List thumbnails in the installed window
status: in-progress
owner: apps-coordinator
area: apps
created: 2026-12-26
updated: 2026-12-26T20:41Z
blocked: Waiting for OS to check the installed Files window after T1710 on a desktop with 657851192. The fixture checks only establish expected pictures.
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
- 2026-12-26T17:39Z OS accepted the three generated image checks alongside Show in Files in the same test account. Use the first desktop with the new List.
- 2026-12-26T17:40Z Offline handoff ready for the OS operator. Two generations gave the same 4,396-byte archive. All 136 payload checksums matched.
  - The instructions separate a live replacement and scrolling away and back in one browser from a later window reopen. They preserve both generated PNGs and keep the Show in Files inputs separate. Installed behavior remains unobserved.
- 2026-12-26T17:41Z Independently matched all 138 archive entries, 136 payload checksums and the two paths after exchange. At 16 and 32 pixels the JPEG colors differed from the key by at most one channel step. The corrupt image failed decoding as intended. Sent OS the verified input and instructions.
- 2026-12-26T17:41Z blocked: Waiting for OS to check the installed Files window after T1710 on a desktop with 657851192. The fixture checks only establish expected pictures.
- 2026-12-26T17:43Z OS confirmed receipt. Check the new folder after both Show in Files cases, including the replacement in the original window.
- 2026-12-26T18:12Z OS confirmed that desktop 30 uses 4f3325d13, matching the Files code for this trial. Inspect the installed List in the same session as T1710 if possible.
- 2026-12-26T20:41Z Desktop 30 is in 0fac40097. The List check still needs the installed window on the test PC after the T1710 selection checks.
