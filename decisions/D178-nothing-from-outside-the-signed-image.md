---
id: D178
title: Product images take no credentials, add-ons or extension images from outside the signed image
status: decided
date: 2026-12-19
decided_by: orchestrator
supersedes: []
superseded_by: []
refined_by: []
specs: [21]
---

# D178: Product images take no credentials, add-ons or extension images from outside the signed image

A product image imports no system credential from the boot partition, the firmware's tables or a virtual machine's host: `systemd.import_credentials=no` is on its signed kernel command line. It merges no system or configuration extension image, signed or not, and it loads no command-line add-on that the machine's Secure Boot list did not sign. The TEST and development image turns the credential import back on, because its development door needs it.

**Status:** decided on 2026-12-19 by the orchestrator (the coordinator of the base system), from tests in a virtual machine and two rounds of reading by two outside review harnesses. The owner can reverse it.

## Context

Our image starts through one signed file that holds the kernel, the first-stage system and a fixed command line. The partition that file lives on is plain FAT and can be written by root on a running system. systemd's boot stub reads more than the signed file from that partition: credential files, add-ons that extend the command line, and extension images that overlay `/usr` or `/etc`. It hands them to the system that starts.

While building the development image (task T216), a test showed that every image of ours, the product included, applied a credential found on that partition when it was sealed to the machine's TPM, and that such a seal needs no binding to the measured state of the start-up. So anything that once ran as root on a machine, or another system started on it, could leave a file there that creates files, adds units or opens a console at every later start, across updates. That defeats what an immutable image with its settings kept in memory is meant to give: a start that depends only on what we signed.

The outside reading of the first fix then found the same shape in a second place: the units that merge extension images were enabled in the image, and the specification named a switch for refusing unsigned images that our version of systemd does not read for them. By systemd's source the boot stub passes such images from the boot partition into the first-stage system, signed or not. Our tests never saw it do so, and nothing merged an image planted there; but that rested on the first-stage system happening not to carry the merging tool, not on anything we had set.

## Options considered

For credentials (systemd 261.5):

1. **Import none in the product**, with the switch on the signed command line. All or nothing: no credential from the boot partition, the firmware's tables or a virtual machine's host reaches any unit.
2. **A list of allowed names kept by us**, by overriding every stock unit that imports a credential (about 25). It closes the same names by enumeration: a unit added by a later systemd imports again until someone notices.
3. **Bind the TPM-sealed machine area to the measurement of what the stub loaded.** It does not stop a credential from being applied; it makes the accounts unreachable after one is planted.
4. **Wait for a filter by name**, which later versions of systemd have. Not in our version, and it does not concern credentials sealed to the TPM.

For extension images: leave the units enabled for a use not yet decided; mask them and set a policy that accepts signed images only; or mask them and set a policy that accepts no image at all.

## Why

Nothing of ours in the product uses an imported credential or an extension image, so refusing all of them costs nothing today and leaves no list to keep. The switch for credentials is read from the command line inside the signed file, which is the one thing on that partition an attacker with root cannot change without breaking the signature. The second option fails silently when systemd changes; the third turns a planted file into a locked machine; the fourth is not available.

For extension images, masking every unit that merges them, omitting the tool from the first-stage system by name, and a policy that takes no image turn a closure that held by accident into one that a later default cannot undo without failing a build. The policy refuses signed images too, on the second outside reading's advice: we sign none and use none, so refusing all of them costs nothing and leaves no question of whose signature would count.

## Costs and accepted consequences

- The product cannot be provisioned through credentials (a first-start setting, an SSH key, a network file) until a later decision allows a named list. When the base reaches a systemd that filters credentials by name, the development image should name only its own.
- An extension image cannot be used for anything, a debugging overlay included, until this is decided again with a signer named.
- The development image still applies credentials from the boot partition. That is its door, and it is never shipped.
- **In a virtual machine the host can undo the switch.** The boot stub appends a string from the virtual firmware's tables to the command line, under Secure Boot too. The host of a virtual machine already controls the guest; on hardware those tables are the firmware's.
- **On hardware the closure rests on the Secure Boot list holding only signers we trust.** The stub accepts an add-on signed by any key in that list, and an add-on's arguments come after ours. A machine that keeps a third-party certificate authority in its list accepts add-ons we never signed. Which keys a machine of ours enrols is not decided (task T246).
- **An older signed boot file without the switch would still start** until there is protection against rollback (task T246). Only test keys exist today: nothing has been signed with a real key, and nothing will be without the switch.
- Whether the TPM binding should also cover what the stub loads beside the signed file is left open (task T248).

## Supersedes and superseded by

Nothing. It corrects section 2.7 of [spec 21](../specs/21-boot-integrity.md), which named a kernel argument for extension images that systemd 261.5 does not read for them.

## Where the detail lives

- [Spec 21](../specs/21-boot-integrity.md), section 2.7: each thing the stub reads from the boot partition, and what refuses it.
- `os/docs/sealing.md`, section 2.6: what was tested and the limits.
- `os/tools/kargs.py`: the one reading of the command line used by the image checks and the tests.
- Integrity tests PC (credentials), PA (add-ons) and PE (extension images), each with a control that shows the way in works where it is allowed. A result passes only when every one of its checks ran.
- Tasks T246 (which signers a machine trusts, older signed images) and T248 (the TPM binding and what is loaded beside the signed image).
