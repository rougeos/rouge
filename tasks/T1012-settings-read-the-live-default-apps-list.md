---
id: T1012
title: Settings — Read the live Default Apps list through Kit
status: in-progress
owner: Settings defaults agent
area: apps
created: 2026-12-23
updated: 2026-12-23T20:05Z
parent: T645
---

## Goal

Use the public Kit T999 reader in the Settings controller. Replace the proposed row and answer types with the shared ones. Keep one list per refresh, localized search, retry and direct invitations together. Do not register a Settings window or change the default.

## Done when

- [ ] Work against the actual list and detail calls. Check recovery from a failed refresh and stale answers with the T1009 cases. Repeated render effects and query changes must not repeat the same list read.
- [ ] Check the public contract with Kit and the Settings tests on both Linux architectures before landing. The installed service and page interaction stay in T645.

## Log

- 2026-12-23T20:05Z started
