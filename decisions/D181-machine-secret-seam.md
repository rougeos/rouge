---
id: D181
title: The machine's secret comes through one seam, with one program per kind of keeper
status: decided
date: 2026-12-19
decided_by: orchestrator
supersedes: []
superseded_by: []
refined_by: [D188]
specs: [4, 21]
---

# D181: The machine's secret comes through one seam, with one program per kind of keeper

Nothing of ours asks a TPM for a secret directly any more. One program, `machine-secret`, asks whichever keeper of secrets the machine has, through a small contract that a keeper's own program implements: a TPM today, a hardware variant's keeper later. The image lists the keepers it may use, in order; the machine decides which one answers; nothing on the disk can choose. A keeper's answer is never used as a key as it is.

## Status

Decided on 2026-12-19 by the base system's coordinator, from a proposal with trials (task T260), after a reading by two outside reviewers. Built with the TPM keeper only. It was not put to the project owner first; the owner can overturn it. Three questions are the owner's and are open: what a product image does on a machine with no keeper at all, whether a keeper that ties secrets to the machine but not to our signed system is acceptable on a product image, and whether a machine may ever fall back to no keeper.

## Context

The machine area ([04](../specs/04-state-model.md) section 3.6) holds what must survive a restart and must not be readable from the disk alone: the account records, later the shared configuration. It is a small encrypted volume opened at every start with a key that only the machine itself can give. Until now that meant two TPM commands written into the area's script.

The first hardware another team is bringing up on our images, Apple Silicon, has no TPM. It has another keeper, the Secure Enclave, which that team says answers only in the running system, needs a folder of its own on persistent storage, and is tied to the machine but, as they describe it today, not to what was started. On 2026-12-19, in a virtual machine with no TPM, we measured what our image does: it starts, but the area is never made, so nobody can have an account.

Reading our own code for this, we also wrote down that the TPM code as built ties the secret to no boot state either: another system started on the same machine can compute it. That is known, tracked separately (T248), and not changed by this decision; it means a keeper without boot binding is not weaker than what is built today.

## Options considered

| Mechanism | Could a keeper other than a TPM fill it? | Why not chosen |
| --- | --- | --- |
| **Our own program, one executable per keeper** | Yes | Chosen |
| systemd's TPM enrolment for encrypted volumes | No, TPM only | And it seals: a slot sealed for the TPM can be made by someone without the machine |
| A PKCS#11 slot | In principle | Seals to a public key: anyone can make such a slot |
| A FIDO2 slot | Only by pretending to be a USB security key | Right shape, absurd plumbing |
| A token plug-in of the encryption library | Yes, as a shared object | Code loaded into a privileged process, and tokens are what the area refuses, because a planted token was a finding of the area's first review |
| The kernel's trusted keys | Only with kernel code per keeper | Off in our kernel; far more work for nothing more |

And for the contract's shape: a keeper that gives one root secret from which our code derives every key, or a keeper that gives a different answer per label. With one root secret, the root is in memory for every use and a leak opens everything. With an answer per label, each use sees only its own. The TPM code already had the second shape.

## What was decided

- **The contract.** A keeper is one executable with four verbs: `probe` (am I on this machine: yes, no, or here but broken), `derive LABEL` (32 bytes, the same at every start for this machine and label, not computable from the disk alone), `describe` (what its binding means, as plain lines: tied to the machine, tied to the boot state or not, what clears it), `clear` (for a factory reset).
- **Derive, never seal.** Nobody without the device may be able to build something that makes our start open an area of their choosing. A keeper that keeps wrapped blobs must refuse a blob it did not make.
- **Labels are ours**: fixed, few, versioned. A keeper never sees a label chosen by a person or an app.
- **A keeper's answer is never the key.** It goes through HKDF-SHA256 with the use and the keeper's name. A weakness in one keeper's output stays in that keeper, and a key made with one keeper never equals one made with another.
- **The machine chooses, never the disk.** The image lists its keepers in order and the first that says "here" is used. The disk is not authenticated, so a recorded choice could be planted. Only "not on this machine" moves on to the next keeper: a keeper that is there but failing stops the start with its reason, and never hands over to a weaker one.
- **A keeper's own state**, when it needs any, is a folder we make for it on the machine's subvolume, root's alone. A keeper's author must assume an attacker can read and replace it: that may at worst stop the area from opening.
- **Root only, bounded.** The program refuses anyone but root, runs a keeper with a time limit and a limit on what it may print, and the key leaves only through a pipe: never a file, an argument or the environment.
- **Existing areas are re-keyed without losing the way back.** An area made before the seam gets the new key added beside the old one; the old one stays, because the previous image, which a machine may go back to, knows only that one. The rule, which holds for every later change of this kind: what a new image writes, the previous image must still open.

## Why this option

It is the only one in which a keeper that is not a TPM is a small program that another team can write against a contract we own and test, inside the paths a hardware variant is already allowed (`os/docs/hardware-variant.md`). It keeps the area's one hard-won property, that it opens only with a derived key and never with anything found in its header. The program and its TPM keeper are about 400 lines.

## What the outside reading changed

Two outside reviewers read the first version. Both, and the coordinator, found the same worst fault: the re-keying removed the old key at the first start, so a machine that went back to its previous image, as it does by itself when a new image fails to start, could no longer open its accounts. The old key now stays. The second: a broken keeper fell through to the next in the list, which is the downgrade this design exists to prevent. One reviewer claimed that a failing keeper gave the encryption tool an empty key that it would accept; measured on our build, the tool refuses a short or empty key, and the program's exit status is now checked before the tool is given anything, so the result does not depend on that.

## What it costs, and what is not built

- An area made with one keeper does not open when a later image lists another keeper first and that one answers. This follows from "the machine chooses". A deliberate way to move an area from one keeper to another does not exist yet.
- A keeper that answers wrongly, but the same way through one whole start, cannot be told from a right one.
- No keeper yet ties the secret to our signed boot state. `describe` says so, and the log records it at every opening.
- A product image on a machine with no keeper still has no area and no accounts; what it does there is a question for the owner (task T260). Decided since (D188, 2026-12-21): the product image refuses to install there, and a separate variant installs with a passphrase at start or with no protection. Built since (2026-12-21, stages three and four of T260): the TEST/dev image carries a stand-in keeper, `none`, listed after the TPM's through a list of its own that no product image may carry (checked on each image's files at build, `os/tools/keepers-check`); it keeps its key in a file on the disk, so it protects nothing against someone holding the disk, and the log says so at every opening. And a hardware variant brings its own keeper through a hook: one executable and one line naming it, under the variant's own paths, asked first; the build check and the start apply one rule to it, and anything wrong with it stops the start. Two outside reviewers read both; their findings and what was fixed are in `os/docs/sealing.md`, section 5.
- The old key slot of re-keyed areas is removed in a later release, once no image from before the seam can be gone back to.

## Links

- [04 State model](../specs/04-state-model.md), sections 3.6 and 8.4; `os/docs/sealing.md`, section 5.
- `os/files/machine-area/machine-secret`, `machine-secret-tpm2`, `rouge-machine-area`.
- Tests MS1 and U3 (`os/tests/integrity.py`), `os/tests/test_machine_secret.py`.
- [D180](D180-machine-id-without-a-tpm.md), the machine ID without a TPM; D110 and D111, the machine area.
