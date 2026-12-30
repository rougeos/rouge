---
id: D133
title: Lab machines trust one long-lived test key; the real keys wait for the signing job
status: decided
date: 2026-12-14
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D429]
specs:
  - specs/21-boot-integrity.md
  - lab/README.md
---

# D133: Lab machines trust one long-lived test key; the real keys wait for the signing job

The test lab's machines enroll one long-lived set of test signing keys, made for the lab and used only for test images. Rouge's real signing keys are not generated yet: they wait until the signing job and the rules for holding them exist.

**Status:** decided on 2026-12-14 by the owner, on the orchestrator's recommendation.

## Context

Until this date every image was signed with throwaway keys made inside one CI run and deleted at its end ([D107](D107-separate-debug-key.md), `os/tools/test-keys`). That works in QEMU, where the test enrolls the run's certificate in a fresh virtual firmware each time. It does not work for a physical machine: each new image would need a new certificate enrolled by hand through the firmware's setup screens.

The first physical test machine arrived on 2026-12-14 (`lab/README.md`). The owner asked whether to generate the real keys first, "so that we don't have to change everything".

## Options considered

1. **Generate the real keys now and sign lab images with them.**
2. **Keep a throwaway key per run** and re-enroll on the lab machine for every image.
3. **One long-lived test key for the lab**, held where the first real key will be held (a GitHub secret, [D121](D121-signing-keys.md)), and never trusted by a product machine.

## Why option 3

These are the orchestrator's reasons; the owner accepted them.

- Everything built today is a test image: it signs in as root by itself and has no protection against being rolled back. An image signed with the real key is trusted by every machine that ever enrolls that key, so one signed test image would be a standing way around Secure Boot until the key is revoked. D107 already keeps debug builds on a key product machines never trust.
- The signing job is designed in `specs/21-boot-integrity.md` but not built, and several of its choices are unconfirmed (Q104): where the private key lives, who approves a signing run, how the offline second key ([D125](D125-second-key-offline.md)) is kept. Generating the real key first would settle its custody by accident.
- Moving to the real key later is small. Machines trust a list of keys (D121), so the change is one more certificate in the list and a different secret in the job. On lab machines it means enrolling one more certificate.
- Option 2 costs a manual firmware step per image, which is the thing the lab is meant to automate.

## What was done

- The keys were generated on 2026-12-14 with `lab/make-lab-keys`, by the orchestrator at the owner's request: a Secure Boot signing key (RSA 2048; its certificate goes into the firmware's `db` list) and a kernel module signing key (RSA 4096; its certificate is written into the kernel), each valid for five years and named "Rouge LAB TEST ... DO NOT TRUST". A second, "next" certificate was made for each list and its private key deleted at once, so the trust lists have the two-key shape of D121.
- The certificates are public and are in `lab/keys/`. SHA-256 fingerprints: `db` 11:7E:5E:DB:6D:B0:C9:50:30:71:8D:56:31:8E:A0:BF:E5:4A:D1:BB:0C:6D:76:28:EA:26:C4:62:D2:23:B1:2C, module 02:23:5A:AE:A3:22:97:5D:60:59:A3:C0:D8:1E:EC:81:35:A9:BB:F8:CE:E0:86:7A:7E:CF:D1:18:65:D1:1F:23.
- The private halves are secrets (`LAB_DB_KEY`, `LAB_MODULE_KEY`) in a GitHub environment named `lab-signing`, which only jobs on `main` and `base/*` branches may use. The owner keeps a copy. No other copy is kept.

Two separate keys, one for boot and one for modules, is the proposal of spec 21 section 6.1 and is not itself decided; the lab follows it so that its signing job has the shape the real one is expected to have.

## What it costs

- Anyone who can push a workflow to an allowed branch of the repository can sign with the lab keys. Agents working on `base/*` branches can. This is accepted because nothing but lab machines trusts them.
- A lab machine with the lab certificate enrolled will boot anything signed with the lab key. Lab machines hold nothing to protect.
- A product image must never carry or trust the lab certificates. Nothing enforces that yet; the signing job has to.
- When the real keys exist, lab machines need one more enrollment, and secrets bound to the boot policy in their TPM are bound again.

## Not built

The signing job that uses the environment, and the enrollment of the lab certificate on the test machine. Both are part of the first hardware install (Q124).

## Related

- [D107](D107-separate-debug-key.md): debug builds use a key product machines never trust.
- [D121](D121-signing-keys.md), [D125](D125-second-key-offline.md), [D129](D129-agent-identity-and-tokens-deferred.md): the plan for the real keys, unchanged.
- Q104 in [specs/open-questions.md](../specs/open-questions.md): the signing choices still open.

## Note, 2026-12-30

The GitHub environment is renamed from `lab-signing` to `dev-boot-signing`, since the keys are the development version's and not the bench's own (tasks T2577 and T2576). GitHub does not give a stored secret back, so the move is made with the next generation of the keys: until that commit is on `main`, `lab-signing` is still in use, and it is deleted afterwards. The secrets carry their generation in their names ([os/docs/dev-keys.md](../os/docs/dev-keys.md)). The keys and who may trust them have changed since this record was written ([D429](D429-the-public-test-image-is-signed.md), [D440](D440-computers-trust-two-offline-keys.md)); the decision stands as refined by them.
