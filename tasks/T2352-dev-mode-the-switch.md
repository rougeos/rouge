---
id: T2352
title: Dev mode: the switch
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-28
updated: 2026-12-28T10:11Z
parent: T826
---

## Goal

An administrator turns dev mode on for their own account, with their password. With it off, nothing changes.

It is the first piece of the dev environments (T826, D432, D457).

## Done when

- [ ] The mark belongs to the system and is written by the account service; no program of the person can set it
- [ ] The words of the call are with Apps and Kit before it is built
- [ ] An account that stops being an administrator loses it

## Log

- 2026-12-28T10:05Z started
- 2026-12-28T10:05Z Reading T826's design and the account service as it is on main. First come the words of the call and half a page for the coordinator; no code before Apps and Kit have them.
- 2026-12-28T10:06Z The coordinator put T1813's stage 4 and T2341 before this. The words and the half page are nearly ready and still go out first; nothing is built.
- 2026-12-28T10:11Z The words and the half page are with the coordinator, for Kit and Apps: a field in the person's own row, a call with their password to switch it on, none to switch it off. It waits behind T1813's stage 4 and T2341.
