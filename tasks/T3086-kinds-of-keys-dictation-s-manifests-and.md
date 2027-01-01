---
id: T3086
title: Kinds of keys: dictation's manifests and the account locks, before anybody has one
status: queued
owner: os-coordinator
area: os
created: 2027-01-01
updated: 2027-01-01T17:42Z
parent: T3084
---

## Goal

Two places use a kind of key that is going out of use, and nobody has such a key or record to keep yet, so a change costs little now and much later.

- The speech models for dictation are checked with an Ed25519 signature. No key has been made.
- When an account is handed over or an administrator can open it, a key is locked with X25519. The record does not say which kind it used, so a later version could not tell old from new.

What was found, with sources: os/docs/key-kinds.md (T3084).

## Done when

- [ ] Dictation's check reads the kind of key from the manifest, takes ML-DSA-65, and no longer takes Ed25519
- [ ] Each account lock names its kind, and an unknown kind is refused in plain words
- [ ] Whether the account locks move to a hybrid with ML-KEM now is decided, with the reason
