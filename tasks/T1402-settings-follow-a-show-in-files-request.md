---
id: T1402
title: Settings — Follow a Show in Files request through a change in the largest files
status: in-progress
owner: Settings storage agent
area: apps
created: 2026-12-24
updated: 2026-12-24T10:43Z
parent: T1129
---

## Goal

T1398 confirmed that Settings can receive the exact entry and both identities from a live measurement. Check what happens when a person presses Show in Files and the storage reading changes, including when the order stays the same.

Use the existing Kit T1041 proposal with generated responses and the earlier selection trial. Keep the window, data format and actual launch disabled.

## Done when

- [ ] Compare two presses, two windows, a replaced reading with equal text, later answers after navigation and an unavailable identity. Preserve the exact bytes, both identities and the original press when calling Kit.
- [ ] Show when Settings can safely display an outcome. Count calls, distinguish every proposed refusal and failure, and report any decision or missing Kit capability. Use a private trial only.

## Log

- 2026-12-24T10:43Z started
- 2026-12-24T10:43Z T1041 expects the original Home-relative bytes and both identities at the press. The caller has no cancellation signal in the proposed call. Kit’s turn signal belongs to Files.
  - The public request is not built. I am checking a direct press with the measured T1398 entries and a controlled recipient, including a result overtaken by the same visible rows.
