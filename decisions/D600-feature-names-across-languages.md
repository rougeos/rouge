---
id: D600
title: Which feature names stay in English across languages
status: decided
date: 2026-12-30
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: []
specs:
  - specs/39-website.md
  - specs/00-vision.md
---

# Which feature names stay in English across languages

Keep **Cosmos**, **Rewind**, **Keystone**, **Tether** and the eventual name of the focused agent mode in English in every language. Translate **Launcher**, **Agents**, **Keyring**, **Peek** and **Workbench** into the language of the interface.

**Status** — Decided on 30 December 2026 by the owner in T1675.

## Context

People encounter the same features on the desktop, in Settings, in the user guide and on the website. Someone who reads about restoring a file with Rewind should be able to find the same name on their computer.

The owner chose the English names in T1675 and asked how Apple handles names across languages. One distinction mattered in particular. **Agents** names the app that manages agents. The planned mode in which someone watches an agent work has its own name to be chosen separately.

## Options considered

- Keep selected names in English and translate the other labels, including Peek and Workbench.
- Keep every branded feature name in English and translate only plain app names such as Launcher and Agents.
- Translate every common word, keeping only Cosmos and the operating system's name unchanged.
- Choose a different split name by name.

## Why

The owner wanted distinctive features to have personality and matching icons. After considering the alternatives, the owner preferred the first split. No further reason for the individual choices was given.

## Costs and consequences

Some English names will appear in otherwise translated sentences. Translators need to know which words are names in context. For example, the name Rewind stays the same while a media player's command to rewind translates normally.

The artwork can be shared across languages. Visible labels and accessible names are localized separately from the drawing. The six icon proposals still await visual review in T2374.

## Relationship to other decisions

This supersedes no earlier decision. It applies [D95](D095-localization-from-the-first-release-our-own.md) to these names. The example the owner gave in [D89](D089-a-built-in-agent-mode.md) was a reference to an existing product. The name for that mode remains open in Q600.

## Details

- [Feature names and icons](../specs/39-website.md#feature-names-and-icons)
- [The planned agent mode](../specs/00-vision.md#refinements-from-the-owner)
- [The owner's choices in T1675](../tasks/T1675-branding-feature-names-and-icon-concepts.md)
