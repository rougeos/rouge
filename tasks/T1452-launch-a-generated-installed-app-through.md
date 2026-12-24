---
id: T1452
title: Launch a generated installed app through the Files controller
status: queued
owner: Files installed apps agent
area: apps
created: 2026-12-24
updated: 2026-12-24T12:46Z
parent: T771
---

## Goal

Follow T968 through the ordinary app list and launch route on a private arm64 test image. The launcher already exercises its own path in G7. Check the Files controller with a harmless local test app that writes a generated version marker and exits normally. Keep the design separate.

## Done when

- [ ] Record whether a fresh Files reader sees the generated entry and whether its normal Start request reaches that exact app once. Compare the reply with the actual marker. Distinguish accepting a request from starting a process.
- [ ] Use the supported test account, existing interfaces and a bounded private guest only. No new permissions, windows, real apps or real data. If a desktop dependency is absent, record the first missing link. Verify guest shutdown.
