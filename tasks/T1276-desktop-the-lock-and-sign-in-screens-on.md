---
id: T1276
title: Desktop: the lock and sign-in screens on the real account service
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-24
updated: 2026-12-24T06:33Z
---

## Goal

The lock screen's form is approved and on main (T310), over invented people. No task yet connects it to the account service, so a person cannot sign in to the desktop through it.

The service is on main and says what the screen needs (specs/26-account-service.md): the list of accounts, each one's state, the sign-in and the sign-out.

Since 3a5c63823 (T617, D404) an account's folder has a third state, closing: from the first step of a sign-out until the folder is shut. The screen may be shown as soon as the person's programs have ended, with that person as being signed out. Others can sign in meanwhile, and the same person can too and waits for the end.

The answer to the sign-out is still read when it comes, for a failure is said there and nowhere else. A state the screen does not know reads as not signed in yet and not gone either.

## Done when

- [ ] A page says which program draws the sign-in screen, how it reaches the account service, and what it never holds or writes down; both outside readers have read it before it is built.
- [ ] A person signs in, locks, unlocks and signs out on an image, with the approved screen.
- [ ] Somebody being signed out is shown so, and another person can sign in meanwhile; a sign-out that failed is said.
- [ ] The OS coordinator has agreed to the limit on password checks at the same time (T1178) that the screen works under.

## Log

- 2026-12-24T06:33Z To settle on the page, from T1262: the volume and the brightness keys go on working while the screen is locked, and their pill is drawn above the lock screen, or not. Today there is no lock screen, so nothing says so.
