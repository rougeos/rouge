---
id: T1754
title: Files — Wait for pending updates in launch and transfer tests
status: queued
owner: Files test agent
area: apps
created: 2026-12-26
updated: 2026-12-26T18:46Z
parent: T1517
---

## Goal

Both Linux unit jobs in 51986543703 reported five React updates outside act in the Files launch tests. A test may finish before the result a person would see.

Identify which actions issue the updates. Wait for them in the tests without changing the behavior under test or hiding warnings.

## Done when

- [ ] Reproduce the warnings and identify which actions trigger them, including any shared setup or cleanup.
- [ ] Repeat the affected tests with no warnings. Keep the checks for window identity, queued opens and transfer results intact.
- [ ] Read the Files suite on both Linux architectures. Record the results and remaining warnings.
