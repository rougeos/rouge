---
id: D139
title: Open source, held to the standard of a commercial product; cloud services may be closed
status: decided
date: 2026-12-14
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D149, D150]
specs:
  - specs/00-vision.md
---

# D139: Open source, held to the standard of a commercial product; cloud services may be closed

The operating system is open source, but the goal is the reliability and quality of a commercial product. The cloud services that will accompany it might not be open source.

**Status:** decided on 2026-12-14 by the owner. It refines the positioning recorded as D2 ("a product for others to install, probably open source"). Whether the cloud services are open is not decided: the owner said they "might not be".

## Context

When telemetry and error reporting were added as a requirement ([D138](D138-telemetry-and-error-reporting.md)), the orchestrator noted a tension between reporting from users' machines and an open-source product whose promise is that the user's data stays in the user's folder. The owner answered with the positioning below.

## The decision

The owner: "It is open source, but the goal is to be closer to a commercial product in reliability/quality. And cloud services might not be open."

## What follows from it

These are the orchestrator's readings, to be corrected if wrong:

- Quality is judged as a product's is: by what users experience on real machines, not by what the source permits. Error reporting ([D138](D138-telemetry-and-error-reporting.md)), certified hardware ([D136](D136-certified-for-rouge.md)) and the measured sleep targets ([D135](D135-sleep-choices.md)) all serve that.
- "Open source" describes the operating system. It does not by itself settle what the services do: recovery keys held for users ([D120](D120-tpm-bound-user-folders.md)), signing with a cloud-held key ([D121](D121-signing-keys.md)), and the receiving end of error reports may be run as closed services.
- What the OS sends to a service remains readable in the OS's own source, whether or not the service is open.

## Options considered

None were discussed. The alternative positions would be a community distribution with no product standard, or a fully open stack including services.

## What it costs

- Closed services limit what outside users can verify or run for themselves. Which services, if any, an installation can do without, or point elsewhere, is not decided.

## Related

- D2 in [specs/open-questions.md](../specs/open-questions.md); [D122](D122-mit-license.md) (MIT for now).
