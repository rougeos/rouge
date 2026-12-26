---
id: T1850
title: Onboarding — Check the caller when the first account state stays unknown
status: in-progress
owner: Setup choices agent
area: apps
created: 2026-12-26
updated: 2026-12-26T23:46Z
parent: T497
---

## Goal

The reviewed Kit T1817 operation now retries an unavailable account reading before asking the person to try again. Check the T1843 and T1836 private Apps caller against a776f1dbd. Starting with an unreadable state must not start account creation.

Use generated inputs, the in-memory example and a controlled clock. This concerns the caller only. Leave the preview, product code, sign-in and system services untouched.

## Done when

- [ ] Check the automatic wait, explicit retry and eventual known state. Check a slow confirmation or sign-in, Back during creation, and an undone attempt. Confirm prior computer choices and pending edits survive as intended, and report any mismatch.
- [ ] Show which results come from the public caller, distinct from Kit’s own tests. Include a comparison with the earlier caller, a bounded replay and a list of remaining installed checks. No real account or personal details.

## Log

- 2026-12-26T23:46Z started
