---
id: T459
title: Check the public Rex multiplexer protocol and libghostty interfaces
status: done
owner: terminal research agent
area: apps
created: 2026-12-22
updated: 2026-12-22T09:08Z
parent: T458
---

## Goal

Read public first-party references for the two candidates. Distinguish whether the protocol is open, what is documented, and which parts a terminal app needs to supply. No implementation.

## Done when

- [x] Report relevant sources, what they support and remaining uncertainty.

## Log

- 2026-12-22T09:04Z started: Checking upstream documentation for protocol availability and terminal embedding.
- 2026-12-22T09:05Z Superlogical publishes automation methods and program status and resume protocols. I found no corresponding first-party specification for a full interactive client.
  - Ghostty documents the stable C ABI of its VT library separately from the wider rendering library.
- 2026-12-22T09:05Z Sent upstream links, version and scope to the coordinator. Independent clients demonstrate feasibility but cannot establish a vendor compatibility commitment. Documentation review only.
- 2026-12-22T09:05Z checked: Report relevant sources, what they support and remaining uncertainty.
- 2026-12-22T09:08Z done

## Result

Checked upstream documentation for libghostty-vt and Rex. D502 distinguishes terminal emulation from session management. Full interactive Rex compatibility remains unverified.
