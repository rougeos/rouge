---
id: D104
title: x86_64 first for now; aarch64 boot-tested on the owner's Mac
status: decided
date: 2026-12-10
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
specs:
  - specs/08-base-build.md
---

# D104: x86_64 first for now; aarch64 boot-tested on the owner's Mac

For now, new work on the OS image is done and proven on x86_64 first. aarch64 images are still built, and are boot-tested on the owner's Mac instead of in the hosted build service.

**Status:** decided on 2026-12-10 by the owner. Both architectures remain targets ([D1](D001-both-architectures.md)); this is about the order of work, not the scope.

## Context

The first from-source image boots on both architectures ([08-base-build.md](../specs/08-base-build.md)). x86_64 is boot-tested automatically in GitHub Actions, whose x86_64 runners can run virtual machines at full speed. The hosted arm runners cannot: an aarch64 boot attempted there timed out after 35 minutes. On the owner's Apple Silicon Mac the same image boots in about 22 seconds, but someone has to start that test.

## Options considered

1. **Keep the Mac as the aarch64 boot test.** Works today, costs nothing, not automatic. Chosen.
2. **Pay for larger hosted arm runners.** About one cent a minute for four cores plus a paid organization plan, and no source was found confirming that those runners can run virtual machines any better than the free ones.
3. **Register the Mac as a build runner,** so the test runs automatically. It means installing an agent on the owner's machine, and on a public repository needs care so that outside contributions cannot run code there.
4. **A slow, emulated boot on the free runners** with a much longer timeout, as a nightly job. Untested.

## Why

The owner: "Keep the mac for now. Make x86 build the priority for now." No further reason was recorded. The context was that paying might not fix the problem and that the Mac already works.

## Costs and accepted consequences

- aarch64 boot regressions are found only when someone runs the test on the Mac, so they can go unnoticed for a while.
- Features proven on x86_64 may need extra work on aarch64 later.

## Supersedes and superseded by

Supersedes nothing. It closed open question Q106. [D117](D117-first-hardware.md) later named the first real hardware for both architectures; it leaves this order of work unchanged.

## Where the detail lives

- [08-base-build.md](../specs/08-base-build.md): the boot tests and their timings on each architecture.
