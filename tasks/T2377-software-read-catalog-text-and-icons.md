---
id: T2377
title: Software — Read catalog text and icons through the Apps service
status: queued
owner: Kit coordinator
area: kit
created: 2026-12-28
updated: 2026-12-28T12:22Z
parent: T516
---

## Goal

Software needs the read-only Text and Art calls from T516 stage C. It cannot open the source’s catalog folder. Wait for the OS wire format after T527. Keep this work with the OS change.

For T508 and T2069, pass the compressed catalog in bounded parts for one named source and both marks. Distinguish a complete reply from a changed catalog, interruption or failure. Cancel when its inventory retires.

For Art, keep the requested size and identity for each catalog or installed icon. An unavailable icon affects one row. A changed catalog invalidates the answer.

## Done when

- [ ] Test a complete catalog, a mid-read replacement and cancellation against the OS examples. No folder access from Software.
- [ ] Verify a missing icon among valid ones and a changed catalog. Give Apps the Kit types and method names for the installed test.
