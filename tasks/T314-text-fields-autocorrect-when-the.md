---
id: T314
title: Text fields: autocorrect when the correction is near certain
status: in-progress
owner: autocorrect research agent
area: kit
created: 2026-12-21
updated: 2026-12-21T09:34Z
---

## Goal

The owner, 2026-12-21:

"New task, since we're going to use the spellcheck package:
1. Can we have autocorrect support when we have high confidence?
2. On macOS, will it use our system or Apple's?"

Text fields correct a misspelled word by themselves when the correction is near certain, and never otherwise.

First a proposal, with the choices that are the owner's: what counts as high confidence (measured on real typos, with the rate of wrong corrections), how a correction is shown and undone, where it is off (passwords, code, names), the setting, and which engine does it on macOS (Apple's, which the framework already uses there for spelling, or ours).

Then the build, in the order the plan gives it.

## Done when

- [ ] What exists today: what the spell checker gives on Linux (suggestions, their order, no score) and what the framework uses on macOS, read from the code at our pin
- [ ] A confidence rule proposed and measured on a public list of real typos: corrections made, wrong corrections made, words left alone
- [ ] A proposal (kit/docs/proposals/autocorrect.md): the rule, the interaction (how a correction shows, how it is undone), the prop and the setting, macOS, the data it needs and its licenses, the effort
- [ ] The choices put to the owner
- [ ] Built and checked, after the owner's answer

## Log

- 2026-12-21T09:34Z started
