---
id: T3084
title: Keys and signatures: what to do about P-256, Ed25519 and RSA
status: done
owner: os-coordinator
area: os
created: 2027-01-01
updated: 2027-01-01T17:42Z
---

## Goal

On 30 December 2026 five American agencies asked everybody to move away from two common kinds of key, P-256 and Ed25519. New signatures with them are to end after 2027. Nobody has said that they are broken. RSA has a later date.

We are still before our first release, so a change is cheap now and expensive later: a computer in somebody's hands checks its updates with the keys that it was given.

To find out: where we, and what we build on, use these keys, what it would take to change each, and what has to be decided before the first product image. Found by the daily reading (T2103); read so far only in news reports.

## Done when

- [x] The statement and the dates are read at their sources, with links
- [x] A list of every place where the system signs, checks a signature or agrees on a key: which kind, who chooses it, whether it can change after a computer is sold
- [x] A proposal: what changes before the first product image, what can wait, what is not ours to choose

## Log

- 2027-01-01T17:33Z started
- 2027-01-01T17:33Z Research started: reading the statement at its sources and listing every use of keys in the sources.
- 2027-01-01T17:39Z Statement and NIST's dates read at CISA and NIST (NSA's own pages refused the fetch). List of uses and a proposal are drafted; for the coordinator to read.
- 2027-01-01T17:39Z Report ready for the coordinator, with a proposal in three lists and one question for the owner.
- 2027-01-01T17:42Z Read at the sources: it is advice to the American private sector; the dates are NIST's own, P-256 and Ed25519 until the end of 2027, RSA and P-384 discouraged from 2029. No attack is claimed. Keys inside hybrids stay allowed.
- 2027-01-01T17:42Z Result: nothing that is fixed in a computer at its installation uses the two kinds. Secure Boot stays RSA-2048, as computers start with nothing else. Update signatures are RSA-4096 and can get a second kind with an update. Two small changes now: T3085.
- 2027-01-01T17:42Z checked: The statement and the dates are read at their sources, with links
- 2027-01-01T17:42Z checked: A list of every place where the system signs, checks a signature or agrees on a key: which kind, who chooses it, whether it can change after a computer is sold
- 2027-01-01T17:42Z checked: A proposal: what changes before the first product image, what can wait, what is not ours to choose
- 2027-01-01T17:42Z Correction: the two small changes are T3086, not T3085.
- 2027-01-01T17:42Z done

## Result

No key that is fixed in a computer at its installation is of the two kinds that are to go out of use. The list of all places, the dates at their sources and what follows are in os/docs/key-kinds.md.

- Secure Boot stays RSA-2048: computers start with nothing else today.
- Update signatures are RSA-4096. A second signature of the new kind can come with an update; whether the first product image already asks for it is decided when the product keys are made.
- Two small changes while they cost nothing: T3086.
