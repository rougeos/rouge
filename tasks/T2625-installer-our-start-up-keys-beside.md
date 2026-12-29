---
id: T2625
title: Installer: our start-up keys beside Windows, with the maker's certificates kept
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-29
updated: 2026-12-29T16:06Z
---

## Goal

With Windows on the same computer, the installer writes our start-up keys and keeps the certificates that are there, so that both systems start with Secure Boot on (D463).

Today it writes no keys beside another system, and a person has to leave Secure Boot off. The test of T1619 shows that both start once the keys are written this way.

The computer has to be put into setup mode by the person first. What the screen says there is part of this task.

## Log

- 2026-12-29T15:27Z started
- 2026-12-29T15:30Z started
- 2026-12-29T15:30Z Design: add our certificates beside those the firmware holds, never replace a list. Building on a work branch from the start-list branch.
- 2026-12-29T16:06Z Built on base/both-keys: the installer adds our certificates beside those the firmware holds, also with Windows on the computer. On virtual firmware the updates test passes, and a power cut before or after each write leaves both systems starting.
