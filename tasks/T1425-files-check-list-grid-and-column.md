---
id: T1425
title: Files — Check list, grid and column thumbnails with the image’s own decoders
status: queued
owner: Files picture agent
area: apps
created: 2026-12-24
updated: 2026-12-24T11:51Z
parent: T524
---

## Goal

T1030 stressed thumbnail lifetime using generated pixels. T1419 confirmed that the guest’s real image helper can read JPEG and PNG. Follow one selected picture through a change of thumbnail size and back, including a quick switch while another read is still running.

Use a disposable arm64 TEST guest, generated pictures and the existing Files readers. No persistent thumbnail cache or changes to a registered design.

## Done when

- [ ] Check both formats with the list, large icon and column sizes. Compare requested and returned pixel sizes and distinguish a selected picture retained by Quick Look from a new thumbnail for another view. Record wrong images, refusals, latency and which reads overlapped.
- [ ] Check that a later request still works after the browser readers close. Review the records, stop the guest and state exactly which parts were simulated. Leave T939’s cache choice and visual verification open.
