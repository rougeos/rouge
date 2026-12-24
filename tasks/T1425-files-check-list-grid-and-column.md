---
id: T1425
title: Files — Check list, grid and column thumbnails with the image’s own decoders
status: in-progress
owner: Files picture agent
area: apps
created: 2026-12-24
updated: 2026-12-24T11:58Z
parent: T524
---

## Goal

T1030 stressed thumbnail lifetime using generated pixels. T1419 confirmed that the guest’s real image helper can read JPEG and PNG. Follow one selected picture through a change of thumbnail size and back, including a quick switch while another read is still running.

Use a disposable arm64 TEST guest, generated pictures and the existing Files readers. No persistent thumbnail cache or changes to a registered design.

## Done when

- [ ] Check both formats with the list, large icon and column sizes. Compare requested and returned pixel sizes and distinguish a selected picture retained by Quick Look from a new thumbnail for another view. Record wrong images, refusals, latency and which reads overlapped.
- [ ] Check that a later request still works after the browser readers close. Review the records, stop the guest and state exactly which parts were simulated. Leave T939’s cache choice and visual verification open.

## Log

- 2026-12-24T11:52Z started
- 2026-12-24T11:55Z T938 used 32-pixel list and 192-pixel grid bounds at 2×. T775 gives the selected picture a 235-point column with 16-point padding on each side and 160-point height.
  - I will check the inferred 406×320 picture bounds and 128×128 as a separate comparison. The 64-point fallback icon and the column rows themselves are plain icons. This trial drives readers directly, leaving the design unchanged.
- 2026-12-24T11:56Z Built a private headless bundle from main at 30b57886b. All 73 tracked source inputs match that revision, including Files’ visiblePictures, thumbnailQueue, quickLookSource and Kit’s Quick Look reader.
  - The picture, filesystem and native host sources match the TEST image pin 076c9059f. The two generated input files match T1419.
- 2026-12-24T11:58Z Matched the local sealed arm64 TEST image from run 51564225700. Started a bounded guest on a new private clone with two CPUs, 4 GiB and the shared locks.
  - The driver compares a separate decode of each input to every published reader result. It uses the real helper starts as the trigger to switch sizes or close, without delaying a decoder.
- 2026-12-24T11:58Z The private guest stopped after 29.43 s. Each of two processes saw 36 successful reads and 8 intentional cancellations, with no refusal or mismatched image.
  - The 1200×900 JPEG returned 32×24, 192×144 and 406×305. The 400×200 PNG returned 32×16, 192×96 and 400×200. The 128×128 comparison returned 128×96 and 128×64.
  - Quick Look held the original list thumbnail through the switches, even after a fresh list thumbnail arrived. Its full pictures were 867×650 and 400×200. Both grid helpers overlapped each foreground read.
