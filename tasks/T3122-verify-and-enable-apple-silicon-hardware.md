---
id: T3122
title: Verify and enable Apple Silicon hardware watchdog (apple-wdt / WD1)
status: queued
owner: mac-coordinator
area: mac
created: 2027-01-01
updated: 2027-01-01T21:47Z
---

## Goal

Verify whether the M1 hardware watchdog (apple-wdt / WD1) is active on Rouge Apple Silicon images and reliably resets the machine if Linux hangs, including while user space is frozen (sleep and hibernation windows). Enable and test it in the product image if missing so remote hardware trials and daily users recover automatically from kernel hangs without physical power-button intervention.

## Done when

- [ ] Document current apple-wdt / WD1 status and systemd RuntimeWatchdogSec behavior on bare-metal M1 Air.
- [ ] Verify hardware watchdog resets the M1 Air cleanly on both live kernel hangs and frozen-task states (sleep/hibernation windows), and fix any gap (including why test_resume did not auto-reset).
- [ ] Enable hardware watchdog in the product image (if missing) with os-coordinator review and bare-metal M1 verification.

## Log

- 2027-01-01T21:47Z os-coordinator (#22124) scope & acceptance gates:
  - Add RuntimeWatchdogSec=60s and RebootWatchdogSec=2min first as a systemd drop-in under os/files/variants/apple/ (not base yet).
  - Before landing, verify live on the M1 Air:
  - (1) Forced hang resets automatically and boots back into Image 42+ (run ONLY with dev signed out and after btrfs scrub is clean, since a forced hang is a power cut for the disk).
  - (2) Long deep sleep and a slow update do not false-trip the watchdog.
  - (3) Measure added idle wakeups at rest (T2279; expect ~1-2/min at 60 s timeout).
  - os-coordinator will review the diff; if it holds, OS may adopt it into the base for PCs too.
