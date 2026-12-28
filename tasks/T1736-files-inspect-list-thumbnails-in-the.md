---
id: T1736
title: Files — Inspect List thumbnails in the installed window
status: done
owner: apps-coordinator
area: apps
created: 2026-12-26
updated: 2026-12-26T22:05Z
parent: T524
---

## Goal

T1703 followed the decoder through the mounted browser with supplied visible rows. On the first image with T524 inspect the ordinary sign-in Files window. Check what a person sees with the real display scale and visible range. Use generated pictures on a test account only.

Coordinate with the Show in Files trial on T1710 so that the same clean image and test account can serve both checks.

## Done when

- [x] Record the image and Kit revisions. Read the window’s own evidence and inspect the picture of the List. Confirm the row height, a JPEG and a PNG in their icon slots, and a regular file icon for a broken image.
- [x] Scroll away and back, replace a visible image and reopen Files. Compare the result to the generated originals. Record what the installed window confirms separately from T1703 timings.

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
- 2026-12-26T22:03Z On the test PC with the thirtieth build: thumbnails, the broken picture's glyph, scrolling away and back, and a picture exchanged under the same name all behave as expected. The new picture showed by itself within a second. After a sign-out and sign-in the window came back in the same folder.
- 2026-12-26T22:04Z unblocked: Received the installed List observations at scale 1. Comparing the captured rows with the generated pictures and the replacement after sign-in.
- 2026-12-26T22:05Z Checked the update record for 0fac40097 and the desktop pin 4f3325d13 on the x86_64 test PC. In the installed List at scale 1 the 16-pixel icons are 24 pixels apart. I compared the yellow plus and blue stripe with the generated JPEG and PNG. The broken JPEG and the GIF shared the image glyph. The text file had its own glyph.
- 2026-12-26T22:05Z checked: Record the image and Kit revisions. Read the window’s own evidence and inspect the picture of the List. Confirm the row height, a JPEG and a PNG in their icon slots, and a regular file icon for a broken image.
- 2026-12-26T22:05Z I checked the green square and violet bars at the end and the original pictures on return. After replacement the same PNG row showed the red picture with a black band in the first capture, taken about a second later. It stayed correct after another scroll. The neighboring rows stayed unchanged.
  - After sign-in the restored List title, 135 items, JPEG and red top of the replacement were visible. A foreground window covered the rest of that row. OS confirmed the replacement in place. The screenshots do not measure the decoder time.
- 2026-12-26T22:05Z checked: Scroll away and back, replace a visible image and reopen Files. Compare the result to the generated originals. Record what the installed window confirms separately from T1703 timings.
- 2026-12-26T22:05Z done

## Result

The installed List showed JPEG and PNG thumbnails, used the image glyph for a broken file and updated a visible replacement without a refresh. Scrolling away and back kept each picture with its file. Signing out and back in restored the same folder.

This checked the test PC at scale 1. The 1× and 2× timings in T1703 came from the separate mounted trial.
