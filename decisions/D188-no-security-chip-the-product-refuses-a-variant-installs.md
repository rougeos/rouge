---
id: D188
title: Without a security chip the product image refuses to install; a separate, harder-to-find variant installs with a passphrase at start or with no protection
status: decided
date: 2026-12-21
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D181]
specs:
  - specs/04-state-model.md
  - specs/21-boot-integrity.md
---

# D188: Without a security chip, the product refuses and a separate variant installs

A product image of Rouge needs a TPM 2.0 or a supported security chip, and refuses to install on a machine that has none it can use. For such machines there is a separate variant, made harder to find, which the owner calls the "unsecure" variant: it protects the machine's own area with a passphrase asked at every start, or with nothing at all.

Two rules go with it. A chip that ties the machine's secret to the machine, but not to which system was started, is accepted, and Settings says so truthfully. A machine that was installed with a chip and later shows none stops with a clear message, and never falls back to the passphrase or to a key on the disk.

**Status:** decided on 2026-12-21 by the owner, answering task T260. Not built: the variant is queued behind the base system's bricks. Its exact form is open ([Q174](../specs/open-questions.md)).

## The decision, in the owner's words

To the first question (what a product image does on a machine with no chip), the owner asked:

> "Could we have a different image variant that offers the boot passphrase option? (That we'll make harder to find on the website)."

The coordinator answered that it could, said what it costs, and asked whether that was the decision. The owner chose "Yes: the product refuses without a chip; a separate passphrase variant, harder to find; (a) and (b) as you lean", and added:

> "Yeah so an "unsecure" variant, that either does the passphrase thing, or just doesn't need any (less secure of course)."

## Context

Each machine has an area of its own, encrypted on its disk: saved Wi-Fi passwords, paired devices, the list of accounts. It is opened at every start with a secret that comes from the machine's security chip, through one seam with one small program per kind of chip ([D181](D181-machine-secret-seam.md)). Without a chip a product image starts and nobody can have an account, because the area cannot open.

Machines without a usable chip exist: older PCs without a TPM 2.0, virtual machines given none, and a Mac until its own keeper is ready. The test and development images already have a plainly labelled stand-in that keeps the key on the disk, so that such machines can be used for development; the product images do not carry it.

## Options considered

Put to the owner for the product image:

1. Refuse to install: a product image needs a TPM 2.0 or a supported security chip. The coordinator's lean: one honest rule, no weak mode to keep safe, and it can be relaxed later.
2. Install with the key on the disk, shown as "Reduced protection".
3. Install and ask for a machine passphrase at every start.
4. Let the person choose between the last two at setup.

The owner's answer keeps the first for the product image and moves the others into a separate variant.

## Why this option

The owner gave no reason beyond the answer itself. What the answer does, in the orchestrator's reading: the product keeps one rule and one promise, and a person who wants Rouge on a machine without a chip can still have it, by a deliberate step, from an image whose name says what it is.

## The two rules that go with it

Both were the coordinator's leans and are decided with the answer.

- **A chip that binds to the machine but not to the system started is accepted.** That is the Secure Enclave as the Mac project describes it, and our own TPM code as it is built today, until the binding to the started system exists (task T248). Settings says truthfully which protection a machine has.
- **A chip that disappears is never replaced by the weak mode.** If a machine was installed with a chip and the chip is later switched off in the firmware or removed, the start stops with a clear message. Otherwise someone holding the machine could switch the chip off and plant an area of their own.

## What it costs

- A person with a machine that has no chip cannot install the product image, and has to find the other one.
- The variant with a passphrase asks at every power-on, before anyone can sign in, and cannot restart unattended: an update that restarts at night waits at the prompt.
- A forgotten passphrase loses the machine's own area. Each account's files have their own key; that they survive the loss of the machine's area is expected and not yet checked.
- The variant with no protection gives the machine's area to whoever holds the disk. It is what the development stand-in does today, in an image meant for people.
- One more image to build, test and publish, though it differs from the product by a few files: the seam already lets a variant bring its own keeper.

## Not settled

- Whether the variant offers both modes and the person chooses at setup, or is one of the two ("either does the passphrase thing, or just doesn't need any").
- Its name, and what "harder to find" means on the site.
- What it is called in Settings, and whether it shows a standing warning as the development stand-in does.
- Whether it may be installed on a machine that does have a chip.

## Links

- The seam and its keepers: [D181](D181-machine-secret-seam.md); the machine's identity without a chip: [D180](D180-machine-id-without-a-tpm.md).
- The machine's area: [specs/04-state-model.md](../specs/04-state-model.md), section 3.6. What a person is shown when the chip refuses: [specs/21-boot-integrity.md](../specs/21-boot-integrity.md).
- Open: tracker Q174. Board task T260.
