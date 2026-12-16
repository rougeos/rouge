---
id: D147
title: A system-wide emoji picker that works in every text field
status: decided
date: 2026-12-15
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: []
specs:
  - specs/00-vision.md
---

# D147: A system-wide emoji picker that works in every text field

Rouge has one emoji picker, provided by the OS, that can insert into any text field in any app.

**Status:** decided on 2026-12-15 by the owner, as a goal. Not designed or built ([Q146](../specs/open-questions.md)).

## The decision, in the owner's words

Among six goals given together:

> "To add to the overall goals: a systemwide emoji picker that works in all text fields. Also, 2fa code autofill from the messaging app. Also: autofill API for 3rd party password managers. Also: our own password manager. Also: cloud services for apps to sync data (like iCloud sync). Also: a self-hosted server for people who want the cloud services without going through us."

This record covers the first.

## Options considered, and why

The owner stated this as a goal and gave no reason with it. No options were compared.

## What it costs, and what is not known

The orchestrator's observations.

- **"All text fields" is the hard part.** Apps on Rouge use several toolkits: our own framework, GTK, Qt, Chromium and Electron, and X11 apps through XWayland (D118). The one path that reaches all of the Wayland ones is the compositor's text-input and input-method protocols, the same path dictation needs (D146). X11 apps need a separate route. Fields that do not use the text-input protocol at all (some games, some terminals) may be out of reach.
- **It is the same building block as dictation:** an input source of ours beside the keyboard. They should be designed together.
- **Emoji data and fonts** follow Unicode releases and need updating with them.

## Relation to other decisions

- D146 (dictation) shares the input path. D63 (behaviour follows the classic macOS guidelines) is the reference for how the picker behaves.

## Where the detail lives

- [specs/00-vision.md](../specs/00-vision.md). Open: [Q146](../specs/open-questions.md).
