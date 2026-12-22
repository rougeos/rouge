---
id: T403
title: An independently updated Flatpak supplies a page inside Settings
status: done
owner: flatpak provider research agent
area: apps
created: 2026-12-22
updated: 2026-12-22T03:49Z
parent: T398
---

## Goal

Check a sandboxed provider process against the current image and framework. Compare a stream of settings controls with an embedded surface. Define the smallest proof and the OS interfaces it would need.

## Done when

- [x] Trace the current launch, communication and display constraints, and report the two models with evidence.

## Log

- 2026-12-22T03:43Z started
- 2026-12-22T03:43Z The guest tests launch a headless command and update its Flatpak. The product image grants no optional permissions today. A two-way pipe still needs a guest test.
- 2026-12-22T03:44Z Propose a signed, per-account Flatpak with a fixed command. A sandboxed reader validates bounded page descriptions and Settings draws native controls. Search uses signed metadata without starting the provider.
  - The first proof should pass a toggle and acknowledgement over pipes, update the package and reopen, then check failure and removal. A foreign view needs a new frame and input bridge.
  - T288 found that an older per-account copy can win. Selecting an approved deployment and granting service access remain separate OS questions. No runtime test here.
- 2026-12-22T03:44Z checked: Trace the current launch, communication and display constraints, and report the two models with evidence.
- 2026-12-22T03:49Z done

## Result

Spec 18 compares a page process sending typed controls with a custom surface. Existing tests cover Flatpak command launch and updates. The proposed round trip still needs a trial.
