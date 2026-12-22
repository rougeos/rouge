---
id: T400
title: How an online account connects to background work and hardware capabilities
status: done
owner: account integration agent
area: apps
created: 2026-12-22
updated: 2026-12-22T03:49Z
parent: T398
---

## Goal

Review the existing system contracts and trace a multi-user online account from opt-in through removal. Distinguish service, provider and hardware ownership. No device-specific research.

## Done when

- [x] Report the supported pieces, open decisions and a minimal lifecycle to the coordinator.

## Log

- 2026-12-22T03:41Z started
- 2026-12-22T03:41Z Settings ships in the image. Its online accounts need a separate user service from local login and encrypted home management. The appearance portal supplies no account API.
- 2026-12-22T03:42Z Reported the proposed account lifecycle and the open choices to the Apps coordinator.
  - Separate identity, provider authorization, app grants and live device availability.
  - Keep sharing tied to the active user. Removing an account leaves machine Wi-Fi settings alone.
  - No hardware or provider compatibility was assessed.
- 2026-12-22T03:42Z checked: Report the supported pieces, open decisions and a minimal lifecycle to the coordinator.
- 2026-12-22T03:49Z done

## Result

Reviewed the lifecycle with OS. Spec 18 covers opt-in, background work, shared hardware and removal. T402 tracks credential storage.
