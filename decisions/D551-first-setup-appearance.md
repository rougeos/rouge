---
id: D551
title: Finish first setup with appearance
status: decided
date: 2026-12-27
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D528]
specs:
  - specs/17-first-party-apps.md
---

# Finish first setup with appearance

Offer the computer’s defaults once. After sign-in, let the person choose how the desktop looks and then open it.

**Status** — Decided on 27 December 2026 by the owner in T497.

## Context

The previous design asked for a computer name, repeated language and keyboard at sign-in and offered default apps, mail, calendar and backup before showing the desktop.

## Options considered

The longer flow gathered these choices in one place. A shorter flow could use the computer’s defaults for a new person and ask about other apps when they first need a choice.

## Why

The owner wanted the computer’s defaults to suffice for new accounts. They can be changed in Settings. Opening Mail or a document without an associated app gives the person a specific choice to make. The owner preferred to leave backup for later.

## Consequences

Setup shows available networks immediately and offers an offline route. It suggests a time zone when it has a basis for one and keeps a city list for manual selection. The computer starts with a default name. A local account still needs recovery.

The top bar and the move into the desktop are shared with the lock screen. Choosing a wallpaper changes the background immediately. Matching the accent automatically is a design trial. The precise name rule and any later reminder about backup remain open.

## Relationship to earlier decisions

This refines the personal part of [D528](D528-first-setup-handoff.md). The handoff at sign-in stays in place. The computer and account preferences in [D421](D421-the-computer-keeps-its-language-keyboard-and-time-zone.md) still apply.

See [First setup](../specs/17-first-party-apps.md#first-setup).
