---
id: T1219
title: Files — Check a folder copy when the destination fills halfway through
status: in-progress
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T04:16Z
parent: T1203
---

## Goal

T1203 covered a single file. A folder can already hold completed files when a later write fails. Repeat the T1182 disk trial with generated nested folders and a real full destination.

Identify what a person can find and safely retry once space returns. Leave the final name and removal choices in T1163 and T1170 open. Keep the trial outside the product.

## Done when

- [ ] Force a write to run out of space after a child finishes. Check original bytes, visible output, incomplete paths and progress. Include a hidden file or a name that cannot be represented as plain text.
- [ ] Restore space. Check for unsolicited work and for changes to existing files on explicit retry. Record a bounded replay and limits, including which copy machinery is simulated.

## Log

- 2026-12-24T04:16Z started
