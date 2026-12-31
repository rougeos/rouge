---
id: D262
title: The languages of the first release
status: decided
date: 2026-12-27
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D263]
refines: [D154, D95]
specs:
  - specs/13-app-framework.md
---

# D262: The languages of the first release

Rouge ships in eight languages: English, German, French, Spanish, Brazilian Portuguese, Italian, Simplified Chinese and Korean.

**Status:** decided by the owner on 2026-12-27, in task T1923. Our own apps can already be read in another language when they start. No translation is finished yet.

## Context

Localization was a goal from the start ([D154](D154-localization.md)) and is part of the first release ([D95](D095-localization-from-the-first-release-our-own.md)), but no list of languages existed. The coordinator suggested English, German, French, Spanish, Brazilian Portuguese and Italian. The owner answered:

> "I'd like to have Chinese and Korean out of the box too."

That left open which Chinese, and whether more languages join.

## The options

1. **The six, with Simplified Chinese and Korean.** Recommended, and chosen.
2. **The same, and Traditional Chinese,** which is written in Taiwan and Hong Kong: a second translation and more ways to type.
3. **The same, and Traditional Chinese and Japanese.** Japanese costs less once Chinese and Korean are done, since its characters come with the same fonts.

## Why

Chinese and Korean are the owner's wish. For the choice among the three the owner gave no reason with the answer. The recommendation rested on the work: every language needs somebody who speaks it to read the translation before the release.

## What it costs

- **Typing.** Chinese and Korean cannot be typed without a program that turns keys into syllables or offers words. Which one ships is a question of its own (task T1922), and so is whether Traditional Chinese can be typed. Both were decided a day later ([D263](D263-chinese-and-korean-are-typed-with-fcitx5-in-our-look.md)).
- **Characters.** The fonts for Chinese and Korean are large, and have to be in the image.
- **Room.** German and French words are longer than English ones, so every screen is tried with them.
- **Readers.** Translations are drafted by agents. For each of the seven, somebody who speaks the language has to be found before the release.

None of the eight is written from right to left. The layout for such languages stays a requirement on the framework, and is not needed for the first release.

## What stays open

What is translated beside the system and its own apps (the store's texts, the guide, the site), how a translation is kept current with each release, and spell checking and dictation for each language ([Q153](../specs/open-questions.md)).

## Where the detail lives

- [specs/13-app-framework.md](../specs/13-app-framework.md); the work is in tasks T165 (localization), T172 (the base system's own texts) and T1922 (typing).
