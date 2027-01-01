---
id: D138
title: Rouge will have telemetry and error reporting
status: decided
date: 2026-12-14
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D576]
specs:
  - specs/00-vision.md
---

# D138: Rouge will have telemetry and error reporting

Rouge will include a telemetry and error reporting system, so that errors that happen on users' machines reach the project and can be fixed. The original decision left how it works open.

**Status:** decided on 2026-12-14 by the owner, as a requirement. [D576](D576-first-setup-privacy.md) settled the switches shown during first setup on December 31. The design of reporting remains open (Q129).

## Context

The requirement was added on the day the first image ran on a physical machine. That day's failures were only understood because someone could look at the machine: its screen, its logs, its firmware settings. A machine in a user's home offers none of that unless the OS reports it.

That context is the orchestrator's reading of the timing. The owner gave the reason in one sentence, quoted below.

## The decision

The owner: "a telemetry/error reporting system so that we can catch errors happening in the wild and fix."

## Options considered

The original requirement left these choices open.

- whether reporting is on by default, asked at first start, or off until switched on;
- what is collected: crashes of our own components, failed updates, boot and sleep failures, hardware identifiers, anything from apps;
- how a report is kept from carrying personal data, given that everything of the user's lives in one folder and that agents work there;
- where reports go, who can read them, and how long they are kept;
- whether the reporting can be inspected and verified by users, as the rest of the OS can;
- how it relates to certification ([D136](D136-certified-for-rouge.md)), which needs evidence from real machines.

## What it costs

- A service to receive reports, and the duty to look after what it receives.
- A trust cost: the product is planned as open source, installed by others, and built around the user's data staying in the user's folder. Reporting that is not plainly limited and visible would work against that. This is the orchestrator's note. The owner's answer to it is [D139](D139-open-source-product-standard.md): the OS is open source, the standard is a commercial product's, and the services might not be open.

## Related

- [D136](D136-certified-for-rouge.md) (certified hardware), [D102](D102-os-integrity-guarantee.md) (what the machine runs is what was shipped).
- Q129 in [specs/open-questions.md](../specs/open-questions.md).
