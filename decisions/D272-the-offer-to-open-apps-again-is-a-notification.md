---
id: D272
title: The offer to open the apps again is a notification
status: decided
date: 2026-12-28
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D242]
specs:
  - specs/02-desktop-environment.md
---

# D272: The offer to open the apps again is a notification

When the apps that were open did not come back by themselves, the desktop offers them in a notification like any other, with "Open" and "Not Now".

**Status:** decided by the owner on 2026-12-28, in task T1806. It is being built.

## Context

[D242](D242-apps-and-windows-come-back.md) has the apps and their windows come back after every end, a crash and a power cut included. One case is left out on purpose: a restore that brings the desktop down is not repeated by itself, and the apps are offered instead. D242 said that the menu bar offers them. Its look had not been drawn.

## The options

1. **An item in the menu bar.**
2. **Our usual notification.** Chosen.
3. **A notification with its answers in sight,** where ours show them under the pointer. The coordinator recommended this one.

## The owner's answer

The owner picked option 2, "our usual notice", without a note.

## Why

The owner gave no reason.

## What it costs

- A notification's buttons show only under the pointer or with the keyboard in it ([D207](D207-notifications-top-end-and-a-column-on-black.md)), so the question does not show its answers at first sight.
- A "Not Now" pressed by mistake ends the offer.

## Open

- The look of the box "Open these apps again" and of the setting, which D242 asks for. They were drawn with this question, and the owner's answer names neither.

## Links

- [restoring-apps.md](../kit/docs/proposals/restoring-apps.md): when apps are set aside, and what is offered
