---
id: D189
title: The TEST/dev image is published for anyone as rouge-dev, for both architectures, with its installer disk in a rolling release
status: decided
date: 2026-12-21
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D194, D429, D449]
refines: []
specs:
  - specs/25-hardware-lab.md
---

# D189: The TEST/dev image is published as `rouge-dev`

The TEST/dev image is published where anyone can pull it, under a new public name, `ghcr.io/rougeos/rouge-dev`, for x86_64 and aarch64. Its installer disk can be downloaded without a login, from a rolling GitHub Release of the repository. The name `rouge` stays reserved for the product.

**Status:** decided on 2026-12-21 by the owner, answering task T254. Not built yet: it is the next piece of the delivery work (task T214).

## The decision, in the owner's words

The question was put on 2026-12-19 with three options. The owner first asked:

> "What are the downsides of keeping that private?"

The coordinator answered (below), and the owner then chose the first option: "Public, as first proposed: the package rouge-dev for both architectures, and the installer disk in a rolling Release".

## Context

People and agents who build on the base system (the desktop, the hardware work, services) need an image they can install and update without the base system's coordinator in the loop. Until now the only image a machine could pull was the lab's, `rouge-lab`, x86_64 only, and an arm64 machine had nothing to update from: it was reinstalled from a build run's files, which need a GitHub login and expire.

The TEST/dev image is for development only. It is sealed with TEST keys, never the product's; root is logged in on its consoles; its SSH server takes keys only; its `dev` account has a published password. It says so in its name and its docs.

## Options considered

1. **Public:** the package `rouge-dev` for both architectures, and the installer disk in a rolling Release. The coordinator's lean.
2. **Publish nothing new for now:** x86_64 machines keep following the public lab image; arm64 machines have nothing to update from.
3. **A private package:** our builds and the Mac project's builds can read it; each machine that updates carries a token.

## Why this option

The owner chose after reading what private would cost, and gave no further reason. What the coordinator had answered:

- A private package puts a secret on every machine that updates. GitHub's registry takes only a classic personal token for a private package, which reads every private package the account can reach; it would sit on machines with root open on the console. The project's rule is that no token goes on a test machine.
- Public packages are free; private ones count against the plan's storage and transfer.
- The lab's image, the same kind of image, is already public.
- Private protects no secret: the repository is public and the image holds none.

## What it costs, and what was accepted

- A public name to live with.
- Anyone can run an image that has root open on its consoles and a published password. The docs say it is for development, to run it with Secure Boot off, and never to enrol the TEST key on a machine of one's own.
- Updates stay by hand for now (the updater's own command). Release names and channels wait for the first real signing key.
- The moving tag follows the rule the lab's tag already has: it moves only when every test of a run on `main` has passed, and never backwards.

## The Release's size limit

A GitHub Release takes files under 2 GiB each, and the installer disk is close to it (1.7 GB at the strongest compression, x86_64, measured). The owner, the same day: "we'll host on cloudflare probably, so release size limit is not something I'd optimize for." So the Release is where the development image's disk is downloaded for now, nothing is built to split files or to stay under the limit beyond the compression setting already chosen, and when a disk no longer fits it moves to other hosting ([Q177](../specs/open-questions.md)).

## Links

- Delivery: [specs/os-plan.md](../specs/os-plan.md), row 6; the install guide, [os/docs/install.md](../os/docs/install.md); the dev image, [os/docs/dev-image.md](../os/docs/dev-image.md).
- The lab's image and its tag: [specs/25-hardware-lab.md](../specs/25-hardware-lab.md).
- Board tasks T254 (the question) and T214 (the building).
