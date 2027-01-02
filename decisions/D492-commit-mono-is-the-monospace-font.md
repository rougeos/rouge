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

Terminal, code and all other monospace text is drawn in Commit Mono, with ligatures off. It takes the place of Fira Code. The characters that it lacks are drawn in Noto Sans Mono, and those that Noto Sans Mono lacks too in DejaVu Sans Mono.

**Status:** decided on 2026-12-31 by the owner, the fonts behind it on the same day after a second comparison. Not built yet (task T2934).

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

## The fonts behind it

Commit Mono has no Cyrillic letters, and lacks a number of signs, such as the ❯ of many prompts. Five fonts were compared behind it, on the same lines of Russian, Greek and prompt signs (T2870).

1. **Noto Sans Mono (chosen, second in the order).** Exactly as wide as Commit Mono, and the most complete in letters: all Cyrillic, old Greek, Vietnamese. It has no italic.
2. **JetBrains Mono.** Exactly as wide, with an italic. It has ❯, but no ✘ and no old Greek.
3. **Fira Code.** 2.5% wider. It has neither sign, and no Vietnamese or italic.
4. **IBM Plex Mono.** Exactly as wide, with an italic. It has neither sign, and no old Greek.
5. **DejaVu Sans Mono (chosen, third in the order).** Almost as wide. The only one of the five with both signs. It has half of Vietnamese.

Of 65 signs that prompts and command-line tools use, Commit Mono and Noto Sans Mono together lack 24. With DejaVu Sans Mono 7 are left: ⎿ ⏺ ⏵ ⏸ ✨ ⧉ ☰. The system looks for those in its other fonts.

The coordinator recommended this order, because both fonts are in the system's image already and fill each other's gaps. The owner chose it. An earlier version of this record named JetBrains Mono; that was the coordinator's choice, made without asking, and not a decision of the owner.

## Open Mono, compared afterwards

On 2027-01-01 the owner asked about a seventh font, Open Mono, and saw it beside Commit Mono (T3022). It has three times as many characters, Cyrillic among them, and an italic with letter shapes of its own. But 341 of its signs, arrows and dots among them, are two columns wide, and run into the next letter in a terminal. The owner kept Commit Mono: "No change. I prefer the one we already have."

## What it costs

- Cyrillic code and text in a terminal is drawn in another design than the Latin letters beside it.
- Cyrillic letters in italic text are not in a real italic, since Noto Sans Mono has none.
- Letters are a little narrower than Fira Code's (0.6 of the size in place of 0.615), so what is laid out by monospace columns gets narrower.

## Links

- [13-app-framework.md](../specs/13-app-framework.md), [the fonts' files](../kit/fonts/README.md). Tasks T2870 and T2934. The files are committed to the repository, as [D97](D097-the-fonts-are-committed-to-the-repository.md) says.
