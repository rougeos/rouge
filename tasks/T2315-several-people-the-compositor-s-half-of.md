---
id: T2315
title: Several people: the compositor's half of the change from one person to another
status: queued
owner: kit coordinator
area: kit
created: 2026-12-28
updated: 2026-12-28T06:49Z
parent: T1939
---

## Goal

Piece 5 of [several-people.md](desktop/compositor/docs/proposals/several-people.md), section 13 and section 3. It lands before the base's half (piece 4), so that the compositor knows the words when the service first says them.

- It asks for somebody else only after a press of the person.
- It learns the three words of the account service, and takes no key on a screen that nobody picked.
- The covers have a way to another person, also when no lock program runs.
- The lock key does what section 3 says, with every layout and over a full screen window.

## Done when

- [ ] Against a stand-in for the service: no press, no request; a late right opens nothing; the word open counts once, behind, and not after a lock or a sleep; with no lock program somebody else signs in; a full screen window is gone after the lock key; each seen red once
- [ ] Both outside readers have read it before it lands, with the base's pieces if they are ready together
- [ ] On main, with the sentences of the lock page that change
