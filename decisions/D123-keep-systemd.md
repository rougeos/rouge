---
id: D123
title: systemd stays as the init and service manager, behind our own interfaces
status: decided
date: 2026-12-11
decided_by: owner on the orchestrator's proposal
supersedes: []
superseded_by: []
refined_by: []
specs:
  - specs/07-from-source-base.md
  - specs/21-boot-integrity.md
  - specs/04-state-model.md
---

# D123: systemd stays as the init and service manager, behind our own interfaces

systemd remains the system's init and service manager: the first program the kernel starts, which starts and supervises everything else. It is kept behind our own interfaces.

**Status:** decided on 2026-12-11 by the owner, on the orchestrator's recommendation. It closed open question Q113.

## Context

The owner asked: "Do you recommend using systemD? Or should we use our own? Considering that everything that runs at the system level will be under our control, we do have a choice."

The base is built from source on freedesktop-sdk ([D18](D018-from-source-base.md)), and every system-level program is ours to choose.

## Options considered

1. **Keep systemd**, choosing which of its parts run and hiding it behind our own interfaces. Recommended.
2. **Write our own init and service manager.**

## Why

The owner: "Ok." No reason was recorded beyond accepting the recommendation.

The orchestrator's reasons: bootc (the tool that installs and updates the OS), the signed kernel file and its measurements, the account service ([D114](D114-homed-behind-our-front-end.md)) and the compositor's seat handling all depend on systemd, and freedesktop-sdk builds around it. What is ours to choose is which of its parts run, and everything a user or an app talks to.

## Costs and accepted consequences

- We depend on systemd's design and release pace, and on features that need recent versions. The systemd version in freedesktop-sdk 26.08.6 is not verified ([21-boot-integrity.md](../specs/21-boot-integrity.md) section 13).
- Hiding systemd behind our own interfaces is work of ours, not designed.

## Supersedes and superseded by

Supersedes nothing. It closed Q113. [D114](D114-homed-behind-our-front-end.md) assumed systemd; this confirms it.

## Where the detail lives

- [07-from-source-base.md](../specs/07-from-source-base.md): what freedesktop-sdk provides.
- [21-boot-integrity.md](../specs/21-boot-integrity.md) sections 2 and 3: the systemd parts in the boot chain.
- [04-state-model.md](../specs/04-state-model.md) section 8: systemd-homed and the sign-in path.
