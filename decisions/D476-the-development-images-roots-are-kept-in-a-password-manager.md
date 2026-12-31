---
id: D476
title: The development image's root keys are kept in a password manager, and one command makes them
status: decided
date: 2026-12-29
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D447]
specs:
  - specs/21-boot-integrity.md
---

# D476: The development image's root keys are kept in a password manager

One command makes all the keys of the development image and asks nothing. The root keys go into one plain file on the owner's disk. The owner adds that file to their password manager and deletes it.

**Status:** decided on 2026-12-29 by the owner, answering task T2294. The command exists and was tried with throwaway keys; the real keys are not made yet.

## Context

[D447](D447-the-development-image-has-offline-root-keys-of-its-own.md) gave the development image two root keys that only the owner holds. The script written for it put each on a USB stick of its own, locked with a passphrase typed by hand. The instructions came to eleven steps and about 15 minutes.

The owner answered: "Yeah I'm not doing ANY of this. This is for the dev keys, give me a simple command to generate on disk and I'll add to 1Password."

## The options

1. Two USB sticks and two passphrases, as proposed.
2. One command that writes the keys to disk, and a password manager to keep them.

## Why

These keys protect a test image that one test computer follows. The effort of the first option belongs to the keys of people's computers, not to these.

## What it means

- `os/tools/dev-keys simple DIR` makes the set of D447: the same certificates, and the same secrets in GitHub.
- The private halves of both roots are in one file, which only the owner's account can read. The command says what to do with it.
- A later signing key is issued from the same file, saved to disk again for that minute.
- Nothing changes for the keys of people's computers ([D440](D440-computers-trust-two-offline-keys.md)). Those are to be made in security tokens and never lie on a disk.

## What it costs, and what is accepted

- From the moment it is made until it is deleted, any program that runs as the owner can read the file, agents included. So "exists nowhere but with the owner" is no longer a promise for these keys.
- Both roots are in one place, so the second is no longer a safeguard against losing the first. If the file is lost, a new set is made and the test computer is set up again.

## Links

- [21-boot-integrity.md](../specs/21-boot-integrity.md), section 8
- Tasks T2294, T1937
