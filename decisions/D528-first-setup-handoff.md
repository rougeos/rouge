---
id: D528
title: Hand off first setup at sign-in
status: decided
date: 2026-12-24
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D551]
refines: []
specs:
  - specs/17-first-party-apps.md
  - specs/10-reactive-data.md
---

# Hand off first setup at sign-in

The first person sees one setup flow. The system guides them through setting up the computer, then hands off to personal setup at first sign-in.

**Status** — Decided on 2026-12-24 UTC by the owner in T864.

## Context

The computer needs an administrator before a desktop session can start. There is no personal account in which to save the answers given on Welcome. Later users need their own setup without repeating the questions about the computer.

## Options

Both options let a person set up the computer offline. One offered a network and asked for a time zone before sign-in. The other deferred both steps until the desktop opened.

## Why

The owner chose “Use the full flow and hand off at sign-in.”

## Consequences

The first person can choose a keyboard, join a network or continue offline, and set the time zone before creating an account. The system must handle interrupted setup before a personal folder exists. Once signed in, each person can resume their own unfinished choices.

T863 separately asks whether language, keyboard and time zone remain computer settings after this handoff.

## Related decisions

[D551](D551-first-setup-appearance.md) narrows personal setup to appearance. This resolves Q502 and supersedes no earlier decision. [D501](D501-restoring-work-in-apps.md) covers resuming from saved answers.

## Specifications

See [the first setup flow](../specs/17-first-party-apps.md#first-setup) and [resuming Onboarding](../specs/10-reactive-data.md#onboarding-without-a-step-counter).
