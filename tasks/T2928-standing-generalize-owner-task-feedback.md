---
id: T2928
title: Standing: generalize owner task feedback into durable guidelines and deterministic checks
status: in-progress
owner: lead-coordinator
area: kit
created: 2026-12-31
updated: 2026-12-31T10:27Z
---

## Goal

Standing recurring task (every 3 days): scan recent owner feedback across task threads, answers, and live-hardware reviews to identify generalizable principles, and turn them into durable guidelines or deterministic automated checks in the repository.

Owner, 2026-12-31:

New guidelines for you since you're lead (you can find various ways to apply): over time, every few days, scan the feedback I gave on tasks, and for things that generally apply, find ways to generalize these into guidelines. These can be either prompts for agents.md, or actual deterministic checks that we build over time to add to the repo. A random could be dialog padding size.

Each sweep:
- Read recent owner messages across tasks/ (Thread entries, Answer sections, and logged owner remarks since the previous sweep).
- Group recurring themes (UI spacing/padding/hit targets, typography/number formatting, animation/motion rules, question-writing clarity, privacy/packaging/rollback invariants, hardware UX).
- Prefer deterministic checks (lint/style/conformance/layout/unit checks filed to the owning area coordinator) wherever a rule can be enforced mechanically; update AGENTS.md, kit/docs/component-style.md, kit/docs/review-checklist.md, or area docs for behavioral/design principles.
- Log what was scanned, what was generalized, and the resulting commits or follow-up tasks.

## Done when

- [ ] Standing task: run a feedback-generalization sweep every 3 days, logging scanned window, distilled guidelines, and resulting deterministic check tasks or doc updates.
