---
id: T2494
title: Accounts: a folder full of tiny files refuses saves while it still shows free space
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-28
updated: 2026-12-29T11:00Z
parent: T2479
---

## Goal

A person whose folder holds very many tiny files is told the truth about the room that is left.

Seen in a trial on our image on 2026-12-28: tiny files filled the file system's own bookkeeping while about 580 MB still read as free. Every save was then refused for 39 to 57 seconds. No old file was lost.

Settings and the warning go by the free space alone, so the person is told that there is room.

Giving the folder more room at 90 % of the bookkeeping put the refusals off by about 20 seconds and did not stop them.

## Done when

- [ ] What a person is told about the room left counts the file system's own bookkeeping too; seen red without the change
- [ ] It is known how often this happens with ordinary use (a mail folder, a developer's folder), with figures

## Log

- 2026-12-29T11:00Z started
- 2026-12-29T11:00Z Reproduced on a loop image: with the folder's bookkeeping full, hundreds of MB read as free while no new file can be made. Any program can read the numbers that show it.
