---
id: T2370
title: Files — Offer a temporary window or Retry when window storage fails
status: queued
owner: apps-coordinator
area: apps
created: 2026-12-28
updated: 2026-12-28T11:54Z
parent: T1207
---

## Goal

After the T1709 launcher change, cover an unavailable window database at first use and when opening another window. Follow D554 and the answer in T1207. Verify that saved visits and transfer records remain intact. Keep an incompatible version and a failed Restore distinct.

## Done when

- [ ] Review the choice between Retry and a temporary window with the owner. No standing notice in the temporary window. Keep the requested folder and let another launch try normal saving.
- [ ] Check the installed app through a busy database, a full disk and recovery. File changes persist, transfers need their durable record and no failed operation replays. Verify rollback against a newer database separately on both architectures.

## Log

- 2026-12-28T11:44Z blocked: Waiting for the T1709 window launcher to land before reviewing the failure choice. Keep the production launcher and transfer checks together.
- 2026-12-28T11:54Z unblocked: The two-window launcher is on main at b34265fc0. The next design review covers Retry and a temporary window without an ongoing notice.
