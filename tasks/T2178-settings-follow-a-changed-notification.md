---
id: T2178
title: Settings — Follow a changed notification answer while the window stays open
status: in-progress
owner: apps-store-writer
area: apps
created: 2026-12-27
updated: 2026-12-27T19:40Z
parent: T1743
---

## Goal

T2168 could keep a previous answer on screen until activation. Try the Settings reader with the Kit T1744 answers.list candidate and the T2156 installation check. Keep the design and main untouched.

Use only generated accounts, apps and replies. Exercise a change from another window and an answer forgotten before the installation notice arrives. Use the Kit test service when available. Never record answer lists or real app identities.

## Done when

- [ ] Without activating the window or using a timer, compare the old reading with the followed answer after another window saves or forgets it. Check both orders of the installation and answer notices. Never send an old press twice.
- [ ] Hold a read across a change. Check the resulting revision, failed or unavailable reads and explicit recovery. Identify any time a stale switch can still be pressed and what the installed check needs.

## Log

- 2026-12-27T19:40Z started
- 2026-12-27T19:40Z The T1744 branch has the new answer source and the fake change signal. Its Apps reader predates the first-start fields.
  - I will use that Kit snapshot with only appsService.ts from T2156 in a private extraction and compare the two notice orders with the previous Settings observer.
