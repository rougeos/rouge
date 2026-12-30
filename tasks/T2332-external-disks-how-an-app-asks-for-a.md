---
id: T2332
title: External disks: how an app asks for a drive, and how an agent uses one without a click
status: in-progress
owner: t2034-external-disks
area: os
created: 2026-12-28
updated: 2026-12-30T00:17Z
parent: T2031
---

## Goal

Some apps need an external drive: a backup, an import of photos, a film player. An agent may need one too, with nobody there to click.

The owner, 2026-12-28 (on T2034): "But for the whole "only available after click", we'll have to see how that feels in practice. Agents might want access without needing the user to click first. We also need to decide how an app requests access to an external drive."

Today an app gets a file or a folder on a drive when the person picks it in the Open or Save dialog, and only until the drive is closed. No app can ask for a drive, or get the same folder again when the drive comes back.

First a short page: how an app asks, what the person sees and what is remembered for a drive that comes back, how an agent of the person uses a drive without a click, and what other systems do. Then one question to the owner (Q402).

## Done when

- [ ] A page with one recommendation, read by Apps and Kit and accepted by the coordinator
- [ ] The owner's answer is recorded

## Log

- 2026-12-30T00:12Z started
- 2026-12-30T00:12Z A page with one recommendation and a draft of Q402 is written (specs/45, a local commit). It waits for the coordinator's reading.
- 2026-12-30T00:17Z The proposal is written (specs/45-external-drives-for-apps.md) and read by Apps, whose points are being worked in: one visit, reading and writing kept apart; what is allowed shown apart from what is in use; the switch for one volume. Then the owner's question goes out.
