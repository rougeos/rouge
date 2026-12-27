---
id: T2002
title: Files — Verify folder creation evidence with the Linux file service
status: in-progress
owner: Files transfer reviewer
area: apps
created: 2026-12-27
updated: 2026-12-27T07:56Z
parent: T1996
---

## Goal

Use Kit’s Linux createFolder and the returned directory handle in a generated tree. Check how a transfer can tell a confirmed result from an unanswered one after restarting. Preserve any earlier copied file.

Cover an occupied name and a replacement at the original path. Include a failed write of the reply if possible. Leave the proposed transfer design unchanged.

## Done when

- [ ] Show what the Linux caller can prove after each outcome. Compare recorded and current directory identities and verify that recovery makes no new folder or file operation.
- [ ] Review the evidence, record the remaining uncertainty and identify the next step for transfer recovery.

## Log

- 2026-12-27T07:56Z started: Checking which creation replies and directory identities survive restart using a generated Linux tree and Kit’s real caller.
