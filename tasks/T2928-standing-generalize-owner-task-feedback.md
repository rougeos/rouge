---
id: T2928
title: Standing: generalize owner task feedback into durable guidelines and deterministic checks
status: in-progress
owner: lead-coordinator
area: kit
created: 2026-12-31
updated: 2027-01-01T21:52Z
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

## Log

- 2026-12-31T10:28Z Started Sweep #1 (2026-12-23 through 2026-12-31 owner feedback across tasks/): scanning Threads, Answers, and logged remarks to extract net-new deterministic checks and concise guidelines.
- 2026-12-31T10:31Z Sweep #1 complete (scanned all 2,928 tasks: 567 owner Thread messages across 134 tasks + 235 Answers, Dec 23-31). Proposed 5 deterministic checks (1: extend component-structure/spacing/style-rules tests to apps/*; 2: text-sizes.test.mjs enforcing 13pt text-xs standard; 3: tabular-nums allow-list check; 4: tools/task thread iteration pre-flight preview/worktree/entry check; 5: expand checks.mjs to apps/* + lint FieldReason/OK-only dialogs/?-titles) and 5 concise doc guidelines (plain-language questions + macOS prior art; visual self-review & interactive previews; reuse shared controls; local-first SQLite + jargon/semicolon-free copy; conditional disambiguation/unbounded lists last/focus stability/contrast). Presented to owner for green-light.
- 2027-01-01T21:52Z Pattern captured from T2891 owner feedback (2027-01-01): (1) Settings & app sub-page design previews must always show the full app window with the real navigation path to the page, never an isolated sub-page alone in a tiny frame; (2) connected user flows (e.g. first-launch permission dialog -> Settings page) should be previewed together as one flow; (3) watch for visual clutter ('too busy, too much text, too many fonts'). Encode in kit/docs/design-rounds.md in the next T2928 generalization pass.
