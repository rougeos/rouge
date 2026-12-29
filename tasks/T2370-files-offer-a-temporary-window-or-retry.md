---
id: T2370
title: Files — Offer a temporary window or Retry when window storage fails
status: queued
owner: apps-coordinator
area: apps
created: 2026-12-28
updated: 2026-12-29T11:17Z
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
- 2026-12-29T06:56Z D282 assigns the pre-migration copy to Kit in T2554. Use its result when an older Files version finds a newer database. Keep this separate from Retry or a temporary window after a storage failure.
  - Check that the person learns which later edits are absent before choosing the earlier copy. Keep the newer database intact and never merge the two or replay transfers.
- 2026-12-29T11:13Z The T2554 Files change explains an upgrade that cannot keep a copy and a newer version that cannot be read. Kit asked us to withhold the earlier copy until work saved in it can survive the next upgrade. Retry and temporary browsing still need review for a failed window save. The installed checks remain open.
- 2026-12-29T11:17Z Next Files change after the desktop 72 startup work at 65d2a9cf16. A person with a full disk may need Files itself to make room. Review both choices from D561 on a readable folder. Keep the temporary window quiet and retry only opening a window. Transfers must still have a durable record.
