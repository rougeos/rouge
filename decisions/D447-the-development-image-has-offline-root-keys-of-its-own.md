---
id: D447
title: The development image has two offline root keys of its own, and its signing keys are made afresh
status: decided
date: 2026-12-27
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D476]
refines: [D429, D440]
specs:
  - specs/21-boot-integrity.md
---

# D447: The development image has two offline root keys of its own

The public development image (`rouge-dev`) is signed the way people's images will be. Two offline keys, which exist nowhere but with the owner, issue the one signing key that is in GitHub. All of its keys are made afresh.

**Status:** decided on 2026-12-27 by the owner, as passed on by the lead coordinator. Nothing of it is built; until it is, the image goes on being signed as [D429](D429-the-public-test-image-is-signed.md) says.

## Context

D429 gave the development image two keys: one signs, in GitHub, and one is a spare that the owner keeps. Computers accept both directly. An agent made them, on the owner's Mac.

A day later [D440](D440-computers-trust-two-offline-keys.md) decided another layout for people's computers: they trust two offline keys only, and the key in GitHub is one that an offline key has issued.

## Why

- **The development image tries out what people will get.** The layout cannot be changed cheaply once people's computers have it, so it is used for real before then.
- **The keys can simply be replaced now.** The test PC is the only installed computer that follows this image, so no version has to accept both the old keys and the new. This gets harder with each computer that is added.

## What it means

- The development image's two root keys are not those of people's images, and no product image trusts them ([D107](D107-separate-debug-key.md)).
- The owner makes them with a script of ours, in a terminal without an agent. Agents write the script and try it with throwaway keys. How they are kept is [D476](D476-the-development-images-roots-are-kept-in-a-password-manager.md).
- The first signing key is new as well. The two keys of D429 are deleted once an image signed by the new one runs on the test PC.
- The test PC is moved by hand, once.

## What it costs, and what is accepted

- Some minutes of the owner's, once, and again when a signing key is replaced.
- A computer that somebody else had installed from an earlier development image would take no further update, and has to be installed anew. None is known.

## What is open

- Whether the signature that an update is checked by can be issued by an offline key in the same way as the one for start-up. D440 left this open; the task's design answers it.

## Links

- [21-boot-integrity.md](../specs/21-boot-integrity.md), sections 5, 6 and 8
- Tasks T2294, T1546, T1937
