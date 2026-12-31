---
id: D492
title: Commit Mono is the monospace font
status: decided
date: 2026-12-31
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D62, D97]
specs:
  - specs/13-app-framework.md
---

# D492: Commit Mono is the monospace font

Terminal, code and all other monospace text is drawn in Commit Mono, with ligatures off. It takes the place of Fira Code. Which font draws the characters that it lacks is open.

**Status:** decided on 2026-12-31 by the owner. Not built yet (task T2934, which waits for the open point below).

## Context

[D62](D062-design-language-first-choices.md) chose Fira Code "for now". The owner had second thoughts and asked for a comparison with other open fonts (T2870). Six were shown in the places where the system uses one: a terminal at 11 and 12 points, code at 12 and 13, and inline code in ordinary sentences, in light and dark.

## Options

All six may be shipped under the SIL Open Font License 1.1.

1. **Fira Code.** What we had. It has Cyrillic, and no italic.
2. **JetBrains Mono.** The coordinator's recommendation: beside Inter its letters are almost exactly the same height, and it has an italic. Its medium and semibold are faint.
3. **Geist Mono.** It has an italic, and lacks more of the signs that terminals use.
4. **IBM Plex Mono.** It has an italic and clear steps between weights, and lacks the most signs.
5. **Commit Mono (chosen).** It has an italic, and the most complete set of signs of the six. It has no Cyrillic.
6. **Monaspace Neon.** The widest, with the smallest small letters.

The owner chose the fifth and gave no reason beyond the comparison.

## What it lacks

Commit Mono has no Cyrillic letters, and lacks a few signs, such as the ❯ of many prompts. The font behind it, for these, is the owner's to choose, from a second comparison (T2870). An earlier version of this record named JetBrains Mono; that was the coordinator's choice, made without asking, and not a decision of the owner.

## What it costs

- Cyrillic code and text in a terminal is drawn in another design than the Latin letters beside it.
- Letters are a little narrower than Fira Code's (0.6 of the size in place of 0.615), so what is laid out by monospace columns gets narrower.

## Open

- The font for the characters that Commit Mono lacks.

## Links

- [13-app-framework.md](../specs/13-app-framework.md), [the fonts' files](../kit/fonts/README.md). Tasks T2870 and T2934. The files are committed to the repository, as [D97](D097-the-fonts-are-committed-to-the-repository.md) says.
