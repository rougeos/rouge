---
id: T2307
title: Accounts: an administrator signs out somebody whose desktop is behind
status: queued
owner: t1940-two-people
area: os
created: 2026-12-28
updated: 2026-12-28T06:57Z
parent: T1940
---

## Goal

An administrator can sign out somebody whose desktop is behind, with their own password.

The owner, 2026-12-28, answering T1939: "option 1: Both as you picked: it stops, and an administrator". Kit records it as D265.

It is asked for at the sign-in screen, or in the administrator's own desktop, never on the other's locked screen. What the other person had not saved is lost, and the desktop says so first.

It has to work when memory is short, since that is when it is needed: a check of a password takes 576 MB, so that much stays free.

Order: after the account service alone changes who is in front (T1940). Without it nobody can be behind.

## Done when

- [ ] A call of the account service signs out another person, for an administrator with their password; anybody else is refused, and a wrong password counts as at a sign-in
- [ ] It ends as any sign-out does: apps are asked to close first, the folder is closed, within the limits of the tests
- [ ] It works with memory filled from the desktop behind and from the one in front, seen on an image
- [ ] Its words are agreed with Kit before it is built; read by both outside readers before it merges

## Log

- 2026-12-28T06:57Z Kit's half of the change between people is T2315; this comes after piece 4 of T1940, which waits for it.
