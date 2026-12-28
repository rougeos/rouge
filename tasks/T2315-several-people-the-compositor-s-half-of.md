---
id: T2315
title: Several people: the compositor's half of the change from one person to another
status: in-progress
owner: t2315-between-people
area: kit
created: 2026-12-28
updated: 2026-12-28T08:11Z
blocked: The page with the lines (050624333) waits for the kit coordinator's reading and then the base's. No code before that word.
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

## Log

- 2026-12-28T07:42Z assigned: t2315-between-people
- 2026-12-28T07:42Z started
- 2026-12-28T07:48Z Plan sent to kit-coordinator. First the page with the lines between the compositor and the account service, then code after their word.
  - Found on the way: today's compositor passes over a field that it does not know in the service's 'ready' (read in the parser's source), so a new service can say there that it knows more, and an image with only one new half changes nothing.
- 2026-12-28T07:51Z The page with the lines is written: branch kit/t2315-between-people, 050624333, desktop/compositor/docs/proposals/between-people-line.md. No code.
  - One connection stays one; the service's three words come at any moment; neither side says a new line before the other has said that it knows them.
  - Read against both sides' source and every example parsed; nothing was run.
  - Waiting for the coordinator's reading, then the base's.
- 2026-12-28T07:51Z blocked: The page with the lines (050624333) waits for the kit coordinator's reading and then the base's. No code before that word.
- 2026-12-28T07:54Z The page is accepted by the coordinator and goes to the base. Its three small remarks are in (who is brought back, a name's length, what counts with no number). The code waits: the sign-in screen's own requests come first (T2326).
- 2026-12-28T08:11Z The base has agreed to the page with five changes, and they are in it: 18f9108af. A sleep ends a change for everyone; every greeter is told get_ready on its first word; the compositor says people as soon as it can; a check goes out in one write; and three limits.
  - One gap is with the coordinator: what a greeter does that is never told get_ready.
