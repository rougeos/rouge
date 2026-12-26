---
id: T1813
title: Accounts: what Settings may ask for a person and for an administrator
status: queued
owner: os-coordinator
area: os
created: 2026-12-26
updated: 2026-12-26T22:38Z
parent: T863
---

## Goal

In Settings a person changes what is their own: their password, the name others see, their language and their keyboard. They can also remove their own account, unless it is the last administrator's. An administrator adds accounts and removes other people's.

Today only the system itself can ask the account service for any of this. A program that runs as a person has one door, the lock screen's, and that one only checks a password.

The design has had this door since 2026-12-15 (spec 26, section 18.4), as a proposal: who may ask, for what, and with which password. It is brought up to date first, with what was decided since: removing one's own account and removing someone else's are two flows (D112, D128, D131), the way an administrator's password is asked for (D422), and no way in for an app in a sandbox.

The switch for a person's app data (D534, T1607) goes its own way: an administrator changes it directly for any account, and only a person who is not one needs an administrator's yes for their own.

## Done when

- [ ] The calls are written down and agreed with Kit and Apps before they are built
- [ ] A person changes their password, name, language and keyboard, and nobody else's
- [ ] An administrator adds and removes an account with their own password in the same request
- [ ] An app in a sandbox and a program in a container are refused, shown by a test for each
- [ ] Read by both outside readers before it merges

## Log

- 2026-12-26T22:37Z reworded the goal; it was:
  - In Settings a person changes what is their own: their password, the name others see, their language and their keyboard. An administrator adds and removes accounts there.
  - Today only the system itself can ask the account service for any of this. A program that runs as a person has one door, the lock screen's, and that one only checks a password.
  - The design has had this door since 2026-12-15 (spec 26, section 18.4), as a proposal: who may ask, for what, and with which password. It is brought up to date first, with what was decided since: the administrator's password for another person's app data (T1607) and for signing others out (T878), and no way in for an app in a sandbox.
- 2026-12-26T22:38Z What the proposal has to answer, from Apps' review for Settings (T1815):
  - Who and what: a list that says which account is oneself, what may be done with each, a reference that stays with an account for its life (a name and a number can come back), and the revision that was looked at. A list that could not read every record says so.
  - Language and keyboard: taken over from the computer, chosen by the person (the plain layout included), or not known; and what is in force beside what is saved.
  - A change: only the one that was looked at is sent; target, revision and right are checked again when it is done, after a prompt too. The answer is one of three: done, refused, not known.
  - Still to say: who shows the recovery key for a further account, what a person sees when removing their own account ends the session, and how Files hears that the switch of T1607 was taken back.
