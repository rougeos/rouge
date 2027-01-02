---
id: T3086
title: Kinds of keys: dictation's manifests and the account locks, before anybody has one
status: in-progress
owner: os-coordinator
area: os
created: 2027-01-01
updated: 2027-01-02T02:44Z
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

## Log

- 2027-01-02T00:43Z started
- 2027-01-02T00:43Z Started on the first item, dictation's manifests (branch base/model-keys, not pushed). The account locks are not part of this piece.
- 2027-01-02T01:14Z Dictation's manifests: ML-DSA-65 written, tests green against OpenSSL 3.5.9 in a Linux build machine. One verify takes about 0.4 ms; a signature file is 4506 bytes, a key file 2699. The element build is queued.
- 2027-01-02T01:48Z Dictation's manifests are ready on base/model-keys (e3d3b4e1bd, not pushed): element builds on aarch64 with its 65 tests, source checks pass. Not yet run in a booted image, and not yet reviewed.
- 2027-01-02T01:49Z First half built and read: dictation's models are signed with ML-DSA-65 (made to hold against quantum computers) in place of Ed25519.
  - Each key and signature names its kind, so a later kind can come beside it.
  - It was changed before any real key exists, so nothing has to be signed again.
  - 65 tests pass in the build for Arm, four of them with the standard's own examples. Two outside reviews run now; it has not been on a started image.
- 2027-01-02T01:55Z Both outside reviews are in. The one that covered the security found no way around the signature and nothing lost against before; the other compared old and new and declined the rest. Smaller points are being repaired: an upper limit on how many models are listed, and a refusal in place of a crash if the computer's own checksum code fails.
- 2027-01-02T02:42Z The small repairs from the reviews are committed on base/model-keys (f7a8d6a7c2, not pushed); tests, source checks and the element build pass again.
- 2027-01-02T02:44Z The first half is done, read from outside and repaired: the files of a dictation model are checked with the new kind of signature (ML-DSA-65). It goes into image 46. What is left here is the second half, the locks of the accounts.
