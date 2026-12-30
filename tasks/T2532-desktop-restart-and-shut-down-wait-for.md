---
id: T2532
title: Desktop: Restart and Shut Down wait for the administrator's question that the leave service asks
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-29
updated: 2026-12-29T04:28Z
parent: T2380
---

## Goal

With others signed in, Restart and Shut Down take an administrator. Today the leave service only says who is signed in, and nothing happens. It will ask for the administrator itself, from the image after the 24th on. The desktop's menu has to know its new words, and must be harmless with the service of today.

It is only for a person's desktop, for restart and shut down with others signed in. The sign-in screen stays as it is (T2455).

What the service will say, in the OS coordinator's words of 2026-12-29:

- A new state before `ready`: `{"parameters":{"state":"asking"},"continues":true}`. The question is up then, or about to be. `ready` or any error can follow it, `AdministratorNeeded` too.
- A new error `com.rougeos.Leave.Declined {how}`: declined, locked, sleep, behind, time, failed. Nothing was begun. At `declined` nothing has to be said.
- A new reason in `Failed`: `busy`. Another question stands, or one ended seconds ago. It can be tried again in a moment.
- `leaveService.ts` gives `Prepare` 60 s in all (`TIMEOUT_MS`) and would hang up on the question. After `asking` it has to wait 11 minutes.
- After `ready` the ten minutes begin at the yes. A lock or a sleep now ends the connection too, without a word.

Somebody who signs in after the yes gives `AdministratorNeeded` with the names of now. A restart that was not prepared still says `AdministratorNeeded`, so it is prepared first.

## Done when

- [ ] With others signed in, Restart and Shut Down in the desktop's menu bring the administrator's question, and go on after a yes
- [ ] The menu waits for the question as long as it may stand, and does not hang up on it after 60 s
- [ ] Each way that the question can end is told as it is, and nothing is said after a no
- [ ] With the leave service of today everything goes as before
- [ ] Each has a line in a check, seen to fail once
