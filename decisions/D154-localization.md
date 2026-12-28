---
id: D154
title: Localization across many languages
status: decided
date: 2026-12-15
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D262]
refines: []
specs:
  - specs/00-vision.md
---

# D154: Localization across many languages

Rouge is localized across many languages.

**Status:** decided on 2026-12-15 by the owner, as a goal on the roadmap. The languages of the first release were chosen on 2026-12-27 ([D262](D262-the-languages-of-the-first-release.md)); the rest of the scope is open ([Q153](../specs/open-questions.md)).

## The decision, in the owner's words

> "goals to add to the roadmap. Number one, payment services for applications so that they can easily charge without requiring payment information, just like Apple does in the App Store, but without taking 30%. And the other one is localization across many languages."

## Options considered, and why

The owner stated this as a goal and gave no reason with it. No options were compared.

## What it costs, and what is not known

The orchestrator's observations.

- **It is cheap to prepare for now and expensive to add later.** Every string in the desktop and the built-in apps has to go through a translation layer from the first line, with plurals and formats for dates, numbers and currencies. This is a requirement on the app framework (spec 13) today, even while only English exists.
- **Right-to-left languages change every layout,** so the component library has to mirror from the start.
- **Languages need more than translated text:** input methods (Chinese, Japanese and Korean cannot be typed without one), fonts, spell checking, and dictation (D146) in that language. Input methods use the same text-input path as the emoji picker (D147) and dictation.
- **Size.** Fonts for Chinese, Japanese and Korean alone are over a hundred megabytes; locale data and translations add to the image. What ships in the image and what is downloaded per language is to be decided.
- **Translation is a standing job:** who translates (a community, paid translators, machines with review), and how a translation is kept current with every release.
- **Not stated:** which languages, in which order, and what "localized" covers (the OS and built-in apps, the store, the documentation, the public site).

## Relation to other decisions

- D146 (dictation), D147 (the emoji picker), and the app framework (spec 13).

## Where the detail lives

- [specs/00-vision.md](../specs/00-vision.md). Open: [Q153](../specs/open-questions.md).
