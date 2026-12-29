---
id: T2568
title: Governance (D477): draft CLA and CONTRIBUTING.md for relicensing rights before accepting external PRs
status: queued
owner: os coordinator
area: os
created: 2026-12-29
updated: 2026-12-29T08:49Z
---

## Goal

Decision D477 (owner, 2026-12-29): "Let's also maybe add a CLA that would let us relicense later."

To keep the legal right to relicense Rouge-authored components later (for example, publishing individual first-party apps on cross-platform app stores whose terms conflict with `GPL-3.0-only`, or offering commercial OEM licenses), external pull requests will require a Contributor License Agreement granting relicensing rights.

- Draft a clean, standard Individual + Corporate CLA (based on a well-known template such as the Harmony Contributor Agreements / Apache-style inbound license with relicensing grant) and a concise `CONTRIBUTING.md`.
- Propose a lightweight GitHub PR check (e.g., CLA Assistant workflow) to enforce signing automatically on external PRs.
- Flag clearly that legal review and owner sign-off are required before accepting outside pull requests.

## Done when

- [ ] Draft Individual and Corporate CLA (Harmony/Apache-style inbound license granting relicensing rights) and CONTRIBUTING.md ready for owner and legal review
- [ ] Owner approves legal-reviewed CLA text and GitHub PR CLA gate (for example CLA Assistant) is configured before external PRs are accepted
