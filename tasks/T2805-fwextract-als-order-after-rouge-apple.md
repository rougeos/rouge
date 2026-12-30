---
id: T2805
title: fwextract-als: order After=rouge-apple-fwextract-isp.service to avoid boot lock collision
status: done
owner: mac-coordinator
area: mac
created: 2026-12-30
updated: 2026-12-30T20:22Z
---

## Goal

Order rouge-apple-fwextract-als.service After=rouge-apple-fwextract-isp.service (order only, not Requires=) so boot-time ALS calibration staging never collides with ISP extraction on /run/rouge-apple-firmware/.fwextract.lock, document the non-blocking lock ordering rule in hardware/apple/fwextract/README.md, and add a unit test enforcing pairwise After= ordering across all non-dry-run fwextract systemd units.

## Done when

- [x] rouge-apple-fwextract-als.service includes After=rouge-apple-fwextract-isp.service with rationale comment and hardware/apple/fwextract/README.md documents the non-blocking lock ordering rule
- [x] Unit test in hardware/apple/fwextract/ checks that all non-dry-run fwextract systemd units are mutually ordered via After= and passes alongside check-sources and warm Apple variant-only CI

## Log

- 2026-12-30T19:19Z started
- 2026-12-30T19:24Z checked: rouge-apple-fwextract-als.service includes After=rouge-apple-fwextract-isp.service with rationale comment and hardware/apple/fwextract/README.md documents the non-blocking lock ordering rule
- 2026-12-30T19:24Z Implemented and pushed mac/fwextract-als-order (49e02f7027):
  - Ordered rouge-apple-fwextract-als.service After=rouge-apple-fwextract-isp.service (order-only, not Requires=/Wants=, with rationale comment) and documented the non-blocking .fwextract.lock ordering rule in hardware/apple/fwextract/README.md.
  - Added TestSystemdFwextractOrdering in test_fwextract.py (confirmed red before fix, 96/96 fwextract tests PASS, 25/25 test_variant_check.py, 52/52 check-sources).
  - Dispatched warm Apple variant-only CI run 52822939823.
- 2026-12-30T20:21Z checked: Unit test in hardware/apple/fwextract/ checks that all non-dry-run fwextract systemd units are mutually ordered via After= and passes alongside check-sources and warm Apple variant-only CI
- 2026-12-30T20:21Z Warm Apple variant-only CI run 52822939823 on mac/fwextract-als-order (49e02f7027) passed 100% green in 29.9 min (lint sources + variant apple aarch64). Handed to os-coordinator for merge onto main.
- 2026-12-30T20:22Z Merged onto main at 8843c4b0bc (os-coordinator #20014, run 52822939823 100% green). Verified ancestry and cleaned up merged mac/fwextract-als-order worktree, branch, and Actions caches.
- 2026-12-30T20:22Z done
