---
id: T2075
title: Files — Identify a confirmed crash on the next manual launch
status: queued
owner: unassigned
area: kit
created: 2026-12-27
updated: 2026-12-27T13:43Z
parent: T1678
---

## Goal

Files was showing two folders when its process crashed. On the next manual launch, Files needs to know which run crashed so it can offer those windows once (T1678, D559). A normal quit, sign-out, system restart, lost compositor or an unknown end must not cause a prompt.

The live AppEnd record can mean a crash or memory pressure and expires when the next run starts. The placement answer from T1771 only says whether a desktop restore remains possible.

Identify the smallest supported way to tie evidence of a crash to the particular previous run and distinguish a manual launch from a desktop restore or background start. Tell Apps which events are certain and which must stay unknown.

## Done when

- [ ] Show a genuine app crash followed by a manual launch and the non-crash cases. Cover a reused placement, a second launch and stale or absent evidence.
- [ ] Document the interface or existing route, how Files can identify the right run, and its limits. Send the result to Apps.
