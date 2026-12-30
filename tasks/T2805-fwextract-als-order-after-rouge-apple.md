---
id: T2805
title: fwextract-als: order After=rouge-apple-fwextract-isp.service to avoid boot lock collision
status: in-progress
owner: mac-coordinator
area: mac
created: 2026-12-30
updated: 2026-12-30T19:19Z
---

## Goal

Order rouge-apple-fwextract-als.service After=rouge-apple-fwextract-isp.service (order only, not Requires=) so boot-time ALS calibration staging never collides with ISP extraction on /run/rouge-apple-firmware/.fwextract.lock, document the non-blocking lock ordering rule in hardware/apple/fwextract/README.md, and add a unit test enforcing pairwise After= ordering across all non-dry-run fwextract systemd units.

## Done when

- [ ] rouge-apple-fwextract-als.service includes After=rouge-apple-fwextract-isp.service with rationale comment and hardware/apple/fwextract/README.md documents the non-blocking lock ordering rule
- [ ] Unit test in hardware/apple/fwextract/ checks that all non-dry-run fwextract systemd units are mutually ordered via After= and passes alongside check-sources and warm Apple variant-only CI

## Log

- 2026-12-30T19:19Z started
