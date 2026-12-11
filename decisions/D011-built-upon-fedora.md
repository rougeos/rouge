---
id: D11
title: Being "built upon Fedora" is accepted
status: superseded
date: 2026-12-10
decided_by: owner
supersedes: []
superseded_by: [D18]
refined_by: []
specs:
  - specs/01-base-system.md
  - specs/06-build-pipeline.md
---

# D11: Being "built upon Fedora" is accepted

With a Fedora base ([D9](D009-fedora-bootc-base.md)), the project accepted Fedora's terms: replace Fedora's branding packages, rebase onto each new Fedora release every six months, and depend on Red Hat's sponsorship of Fedora.

**Status:** superseded on 2026-12-10 by [D18](D018-from-source-base.md), together with D9. Decided by the owner.

## Context

The base analysis asked the owner whether depending on Fedora was acceptable ([01-base-system.md](../specs/01-base-system.md) section 7, question 2):

- **Trademark.** Fedora allows derivatives under another name, but a modified Fedora must remove Fedora's logo and release packages, and may say "built upon Fedora" only if it is clear the product is not Fedora.
- **Cadence.** Fedora releases about every six months, each supported for about thirteen months, so a derivative rebases twice a year.
- **Governance.** Fedora is sponsored mainly by Red Hat. The analysis offered a community-governed upstream (Debian) as the alternative, at the cost of more hardware work.

## Options considered

- Accept Fedora's terms.
- Prefer a community-governed upstream such as Debian.

## Why

Accepted together with the Fedora base. No separate reason was recorded.

## Costs and accepted consequences

Those listed above. The first image slice already replaced Fedora's release and logo packages with generic ones and failed the build if any Fedora branding package remained ([06-build-pipeline.md](../specs/06-build-pipeline.md) section 1.1).

## Supersedes and superseded by

Superseded the same day by [D18](D018-from-source-base.md). On the from-source base there are no Fedora trademark obligations and no six-monthly rebase; freedesktop-sdk has one major release a year, supported for two years. One dependency on Fedora may remain: using Fedora's Microsoft-signed shim to boot our own signed kernel, which is how one existing from-source project handles Secure Boot. Whether that is acceptable is open (Q33).

## Where the detail lives

- [01-base-system.md](../specs/01-base-system.md) sections 3.3 (trademark and costs) and 7.
