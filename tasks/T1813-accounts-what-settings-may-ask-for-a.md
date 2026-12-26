---
id: T1813
title: Accounts: what Settings may ask for a person and for an administrator
status: queued
owner: os-coordinator
area: os
created: 2026-12-26
updated: 2026-12-26T22:27Z
parent: T863
---

## Goal

In Settings a person changes what is their own: their password, the name others see, their language and their keyboard. An administrator adds and removes accounts there.

Today only the system itself can ask the account service for any of this. A program that runs as a person has one door, the lock screen's, and that one only checks a password.

The design has had this door since 2026-12-15 (spec 26, section 18.4), as a proposal: who may ask, for what, and with which password. It is brought up to date first, with what was decided since: the administrator's password for another person's app data (T1607) and for signing others out (T878), and no way in for an app in a sandbox.

## Done when

- [ ] The calls are written down and agreed with Kit and Apps before they are built
- [ ] A person changes their password, name, language and keyboard, and nobody else's
- [ ] An administrator adds and removes an account with their own password in the same request
- [ ] An app in a sandbox and a program in a container are refused, shown by a test for each
- [ ] Read by both outside readers before it merges
