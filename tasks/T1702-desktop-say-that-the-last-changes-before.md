---
id: T1702
title: Desktop: say that the last changes before a power cut may be missing
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-26
updated: 2026-12-26T20:41Z
parent: T1621
---

## Goal

After a power cut a person's folder can open without its last changes. The desktop tells them, once a session.

The account service writes `/run/rouge/notices/<uid>.json`, readable by that account alone, before the session starts and only when there is something to say: `{"last_changes_lost": true}`. No file means nothing to say. Unknown fields are passed over. The file goes away at an ordinary sign-out, so nothing is answered.

What is true, for the words: the computer stopped without shutting down, everything opens again, and what was changed in the last moments before may be missing.

## Done when

- [ ] With the field true, one notification at the session's start that stays until it is closed
- [ ] No file, an empty one or an unknown field shows nothing

## Log

- 2026-12-26T17:17Z Waits for the second step of T1599: the desktop has no notifications yet, and its own notices (this one, an app that quit unexpectedly) are the first to use them.
- 2026-12-26T20:41Z The base's file is on main (T1621). The notice itself is built with the desktop's other notices, in T1781; this closes with it.
