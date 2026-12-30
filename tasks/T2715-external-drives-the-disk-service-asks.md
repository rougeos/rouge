---
id: T2715
title: External drives: the disk service asks once and then opens a drive by itself
status: queued
owner: os-coordinator
area: os
created: 2026-12-30
updated: 2026-12-30T05:32Z
parent: T2332
---

## Goal

An external drive asks once and then opens by itself (D569, the owner on T2332, 2026-12-29).

This is the disk service's half: how a drive is known again, who said yes, and when it opens. The question itself is drawn by the desktop. The design is specs/45-external-drives-for-apps.md, sections 2 and 3.

## Done when

- [ ] A new drive asks the person at the screen once, and nothing on it is read before the yes
- [ ] A drive with a yes opens when it is plugged in, at the unlock, at the sign-in after a restart, and after the computer cut it off in sleep
- [ ] At a locked or signed-out screen nothing opens, and one person's yes opens nothing for another
- [ ] The desktop has the interface: the question, its answer, the list of known drives and Forget
- [ ] Both outside readers have read it

## Log

- 2026-12-30T05:32Z What this waited for is settled: the stick that was not seen was the test's fault (T2305). It can start; it comes after what the M1 laptop needs.
