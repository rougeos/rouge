---
id: D49
title: We are the platform vendor, with our own UI style
status: decided
date: 2026-12-14
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
specs:
  - specs/02-desktop-environment.md
---

# D49: We are the platform vendor, with our own UI style

The project is the vendor of its platform. It has its own UI style, used by the desktop environment and by every app it ships.

**Status:** decided on 2026-12-14 by the owner.

## Context

While the UI framework was being chosen, several candidates were frameworks that render with "the platform's native toolkit" and aim to look like whatever the platform vendor ships. On Linux today that means GNOME's or KDE's look. The owner stated the project's position to give the evaluation full context.

## Options considered

- **Adopt an existing desktop's look,** such as GNOME's through libadwaita. Least work; third-party apps match at once.
- **Our own style, as the vendor (chosen).** The desktop and first-party apps define what "native" looks like on this platform.

## Why

Stated by the owner as a goal of the project: "we are going to be the vendor. We will have our own UI style, for the desktop environment and all the apps we ship." It follows from D3, which set the direction of the look. No further reason was given.

## Costs and accepted consequences

- A design system is ours to create and maintain: components, spacing, colour, type and motion.
- Any toolkit we build on must be restylable at the platform level, so that every app follows our style without each app doing the work. A framework that can only look like another vendor's platform does not fit.
- Third-party apps from Flathub are written for GNOME's or KDE's look; making them sit well beside ours is extra work (themes for GTK and Qt).

## Supersedes and superseded by

Supersedes nothing. Builds on D3 (the desktop's style).

## Where the detail lives

- [specs/02-desktop-environment.md](../specs/02-desktop-environment.md), section 10.12
- [specs/open-questions.md](../specs/open-questions.md), Q4
