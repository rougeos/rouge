---
id: T170
title: Localization, stage 1: write localized (the package, the transform, the Tasks app)
status: in-progress
owner: localization build agent (the checks agent)
area: kit
created: 2026-12-18
updated: 2026-12-21T23:33Z
parent: T165
---

## Goal

Stage 1 of the localization build plan (kit/docs/proposals/localization.md, section 9.2; D95): from the day it lands, every new text is written as <Tr> or t. Waits on the owner's four choices (T165).

## Done when

- [ ] The package @rouge-kit/intl: Tr, t, t.string, Plural, Select, Ordinal, the message value's type, a first useLocale
- [ ] The transform in the build plugin's pass: ids, the message, named values, the build errors (a value that is not a name, a shadowed t), proven on the list of cases taken from the existing library's own
- [ ] The reconciler and our text props accept a message value; an English run time; a pseudo-language made from the English
- [ ] The Tasks app converted: its strings table and its hand-made English plurals gone, its checks and pictures unchanged, and a pseudo-language run of its entries with every visible text bracketed
- [ ] AGENTS.md and kit/docs/component-style.md say that new text is written localized; the workflow run read by the coordinator; landed on main

## Log

- 2026-12-21T23:30Z assigned: localization build agent (the checks agent)
- 2026-12-21T23:30Z started
- 2026-12-21T23:30Z Unblocked by the owner's four choices (D217, 2026-12-21). Started; branch kit/t170-intl.
- 2026-12-21T23:33Z Picked up from the coordinator's brief.
  - Read: D217, the proposal's sections 3, 6 and 9, kit/docs/component-style.md, the style build pass (packages/style/src/transform.mjs, plugins.mjs), and the reconciler's text and label paths.
  - Worktree on kit/t170-intl, from main eeda391a.
  - Stage 1 of the coordinator's order is next: the package @rouge-kit/intl with unit tests, and the MF2 subset written as a list.
