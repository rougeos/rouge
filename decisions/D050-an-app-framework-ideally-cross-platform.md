---
id: D50
title: We ship a framework for building apps, ideally cross-platform
status: decided
date: 2026-12-14
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
specs:
  - specs/02-desktop-environment.md
---

# D50: We ship a framework for building apps, ideally cross-platform

The project ships a framework that makes it easy to build apps for its platform. Ideally it is cross-platform: one codebase gives an app that runs and looks native on our OS and can also target macOS and Windows. The web is not a required target.

**Status:** decided on 2026-12-14 by the owner.

## Context

Until now the UI framework was being chosen for the project's own shell and first-party apps. The owner widened the goal: the framework is also a product for other developers. A new platform has few apps, and a developer who must write an app for it alone has little reason to.

## Options considered

- **A framework for our own apps only.** Third parties use GTK, Qt or whatever they like.
- **A framework for third parties, for our OS only.**
- **A framework for third parties that also targets macOS and Windows (chosen as the ideal).**

## Why

The owner's stated reason: people should be able to "easily build an app that runs on our new OS and looks native, while also being able to target Mac/Windows at the same time from a single codebase." The owner called the cross-platform part ideal, not required. The owner added the same day that the multi-platform story does not need to support the web.

## Costs and accepted consequences

- The framework is judged as a product for outside developers: documentation, stability, tooling and a familiar programming model weigh more than they would for internal use.
- How far each candidate reaches macOS and Windows becomes a selection criterion. A toolkit that is good on Linux only scores lower.
- An open design choice follows: on macOS and Windows, does an app look like our platform (the framework draws everything itself) or like the host platform (the framework maps onto each platform's own controls)? This is not decided.
- Supporting other platforms is ongoing work we would own or share with an upstream project.

## Supersedes and superseded by

Supersedes nothing. Widens D41 and D43 to D45, which were written with first-party apps in mind.

## Where the detail lives

- [specs/02-desktop-environment.md](../specs/02-desktop-environment.md), section 10.12
- [specs/open-questions.md](../specs/open-questions.md), Q4
