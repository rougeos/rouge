---
id: T2076
title: Files — Scope the thumbnail store to one account and each disk opening
status: queued
owner: apps-cache-scope
area: apps
created: 2026-12-27
updated: 2026-12-27T13:43Z
parent: T1735
---

## Goal

Bring the private T1735 reader forward with the 100 MB limit across views (D558) and the disk replacement case from T2051. Never serve a previous drive’s image when the replacement matches its file details.

Keep the change isolated from List layout. Use Kit’s cache directory and check the current original before publishing a hit. Missing storage means memory alone.

## Done when

- [ ] Check the limit in bytes including database overhead, reopen, fallback and a replacement during a delayed read or save. A new process must retain correct Home entries without reusing another drive’s pictures.
- [ ] Report what can be integrated now, how to repeat the check and what needs an installed system or real disk. Leave the work for review.
