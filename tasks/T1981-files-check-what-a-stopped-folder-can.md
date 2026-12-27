---
id: T1981
title: Files — Check what a stopped folder can report after reopening
status: in-progress
owner: Files transfer reviewer
area: apps
created: 2026-12-27
updated: 2026-12-27T06:36Z
parent: T1170
---

## Goal

Compare the stopped folder shown in T1935 with what the current transfer queue and database can prove on reopening (D549). Use generated files and an isolated database. Leave the active T797 and T1689 designs alone.

Try a stop after one file finishes, a result arriving after Stop and a restart before a result is committed. Keep unrelated work at the destination intact. Identify what belongs in Files and what requires an answer from Kit.

## Done when

- [ ] Trace the current queue and replay what a second reader and a reopened database can see. Distinguish a known completed file from an uncertain one. State which part uses a stand-in.
- [ ] Review the gap against D549 and the existing Kit work. Record the smallest next step without claiming support for a real folder producer.

## Log

- 2026-12-27T06:36Z started: Tracing a pending stop in the current transfer queue and journal. I will compare the final count and uncertain outcomes across readers and process restart with generated data.
