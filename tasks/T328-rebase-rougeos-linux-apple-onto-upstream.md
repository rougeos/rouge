---
id: T328
title: Rebase rougeos/linux-apple onto upstream aurora-silicon/linux
status: queued
owner: coordinator
area: mac
created: 2026-12-21
updated: 2026-12-21T10:35Z
---

## Goal

Periodically rebase the rougeos/linux-apple kernel fork onto upstream aurora-silicon/linux and the current Linux stable point release so Apple Silicon hardware support stays current with upstream fixes and new SoC bring-up.

Tracks the recurring rebase cadence agreed with the owner (same model as rougeos/rune). Each rebase verifies clean application of Rouge commits, zero D193 Apple interface note leaks, kernel-check compliance, and bare-metal M1 HIL validation before bumping the pinned commit ref in os/elements/variants/apple/kernel.bst.

## Done when

- [ ] Rebase rougeos/linux-apple onto latest pinned aurora-silicon/linux and current Linux 7.3.x/7.x stable release
- [ ] Verify zero D193 Apple interface notes in commits and commit messages (pre-push check)
- [ ] Pass os/tools/kernel-check, CI variant apple (aarch64) build, and bare-metal M1 HIL suite before landing the kernel.bst ref bump

## Log

- 2026-12-21T10:35Z Recorded D195 rebase details:
  - Upstream target: aurora-silicon/linux branch main (plus current Linux 7.3.x / 7.x stable point release).
  - Cadence: monthly (or sooner when upstream ships significant Apple Silicon fixes or M2-M5 SoC bring-up).
  - Branch & pin discipline: Rouge commits live on branch rouge-apple-<ver>; every commit pinned by os/elements/variants/apple/kernel.bst carries an immutable tag (e.g. rouge-apple-7.3.9-rev6g) so a rebase never orphans a pinned commit.
