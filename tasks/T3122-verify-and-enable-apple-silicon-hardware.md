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
