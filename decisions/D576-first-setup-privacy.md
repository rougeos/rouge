---
id: D576
title: Start all three privacy switches on during first setup
status: decided
date: 2026-12-31
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D138, D467]
specs:
  - specs/17-first-party-apps.md
---

# Start all three privacy switches on during first setup

Show location services, sharing usage data and sending error reports on one page. Each switch starts on and the person can turn each one off independently.

**Decided on 31 December 2026 by the owner in T497.**

## Context

[D138](D138-telemetry-and-error-reporting.md) calls for error reporting. [D467](D467-finding-where-the-computer-is.md) offers location during setup. On December 30 the owner asked to present both choices on the same page and to start location services on.

## Options considered

The first preview had all three switches off. The next kept usage data and error reports off, as the lead coordinator directed, and turned on location services. The owner then chose to start all three on.

## Why

The owner gave a preference without a further reason.

> Enable all by default.

## Consequences

A person who wants no sharing needs to switch off all three choices. Explain what each shares and who receives it before the person continues. If location is off, the person can enter a city or town. Each app still needs its own permission to use location.

The initial settings alone do not authorize sending any data from the preview. The report contents, destination and protections remain open in [Q129](../specs/open-questions.md).

## Relationship to earlier decisions

This replaces the lead coordinator’s December 30 instruction on the two reporting switches. It refines D138 and D467 without changing the location service or settling how reporting works.

## Specification

See [First setup](../specs/17-first-party-apps.md#first-setup).
