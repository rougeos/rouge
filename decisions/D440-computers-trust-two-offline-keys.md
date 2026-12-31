---
id: D440
title: Computers trust only two offline keys, and the key in GitHub is issued by one of them
status: decided
date: 2026-12-27
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D447]
refines: [D121, D125]
specs:
  - specs/21-boot-integrity.md
---

# D440: Computers trust only two offline keys, and the key in GitHub is issued by one of them

A computer's list of trusted keys holds two keys that the owner keeps offline, and no key that is in GitHub. The one key in GitHub signs releases because an offline key has vouched for it. When it is replaced, a short notice signed offline makes every updated computer refuse what the old one signed.

**Status:** decided on 2026-12-27 by the owner, answering task T246 (the first of two options). It works in virtual machines with test keys. The part that people's computers need is not built, no real key exists, and the firmware of a real computer is still to be tried.

## Context

[D121](D121-signing-keys.md) and [D125](D125-second-key-offline.md) had every computer trust two keys: the one in GitHub that signs releases, and one kept offline to turn to when the first leaks.

Two things were missing from that. Replacing a leaked key meant changing the list of trusted keys in every computer's firmware: add the new key, then remove the old one. If that goes wrong, the computer does not start. And every release that we ever signed stays startable, with whatever hole it had, for whoever puts it back.

The key in GitHub is the likelier one to leak. It is used at every release, on a machine that is not ours and that runs other people's code while it builds. An offline key is used about once a year, for a minute.

## The options

1. Computers trust only the offline keys, and the GitHub key is a certificate that one of them issued.
2. Computers trust the GitHub key directly, as decided before. Replacing it means changing the trusted keys on every computer.

A third way to stop old releases, a version counter in the computer's security chip, was looked at and left out: software on the computer can remove and make again the kind that a release could name, and the other kind differs from chip to chip.

## Why

The owner took the first option, as recommended, after asking how much likelier a leak of the GitHub key is, and how a key is withdrawn at all if not by a new release. (It is by a release: nothing reaches people's computers in another way.) With the answer they wrote: "Ok. And so then we don't need to ship two github keys, we just need two offline keys so that we can still rotate?" That is so.

- **One key in GitHub at a time.** Its replacement is made and vouched for when it is needed; no spare lies there.
- **Two offline keys**, so that losing one does not end our ability to replace the GitHub key or to withdraw it. Either can do both.
- The list of trusted keys on people's computers never has to be changed for a leak or a serious hole. One line is added to the list of refused keys, which firmware makers already use in this way.

## What it means

- The certificate in GitHub has a number, its generation. All releases signed with it belong to that generation. Ordinary releases stay in the same one.
- After a leak, or a hole so serious that no old release may start again, an offline key issues the next generation and signs a notice that refuses the last one. The next releases carry the notice.
- A computer hands the notice to its firmware only when the version it runs has proved itself, the version it keeps to go back to is of the new generation too, and so is its boot loader. So going back one version, and falling back from an update that does not start, keep working.

## What it costs, and what is accepted

- The owner's offline key is needed at each such change. That is once for each leak or serious hole, not once for each release.
- A computer that gets no updates goes on trusting the old key.
- With Secure Boot off, none of this holds (D106).
- The layout cannot be changed cheaply once computers have it, so it is in place before the first real key signs anything.
- Apple Silicon computers have no such lists. What takes their place there is open (Q114).

## What is open

- Whether real firmware behaves as the virtual one did, and whether it asks a person for a code when the notice is added. That needs a person beside the computer.
- The keys that check an update before it is installed ([D429](D429-the-public-test-image-is-signed.md) for the development image) are a list of their own, inside the image. For the first release it is to be seen whether they take the same form.
- What a person's folder is bound to in the security chip (Q138) must follow the offline keys too, not the generation.

## Links

- [21-boot-integrity.md](../specs/21-boot-integrity.md), sections 5 and 6.
- [D106](D106-secure-boot-encouraged.md), [D121](D121-signing-keys.md), [D125](D125-second-key-offline.md).
- Tasks T246 and T248.
