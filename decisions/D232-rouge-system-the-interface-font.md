---
id: D232
title: "The interface font is one name, Rouge System: Inter, then Inter Thai, then Pretendard for Korean, then Noto for everything else"
status: decided
date: 2026-12-23
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D62, D97]
specs:
  - specs/13-app-framework.md
  - kit/fonts/README.md
---

# D232: Rouge System, the interface font and what it falls back to

Text of the interface is drawn in **Rouge System**. That is one name for an order of fonts, not one font file: Inter, then Inter Thai for Thai, then Pretendard for Korean, then Noto for every other script, Japanese and Chinese included.

The Thai and Korean files are cut down to what Inter lacks, and renamed.

**Status:** decided on 2026-12-23 by the owner, answering task T251. Not built yet.

## Context

D62 chose Inter for the interface. Inter has Latin, Greek and Cyrillic letters. Every other script has to come from another font, and until now that was Noto for all of them.

The owner first asked why Noto was there at all: "Why is Noto Sans in the picture at all here? I never mentioned it. Is it because Inter lacks characters?" It is. After seeing Inter and Noto side by side: "Ok so clearly we want Inter. Can you search online if there are other fonts than noto that would look closer to inter to use as a fallback?"

Two were found that are drawn to go with Inter, both under the SIL Open Font License 1.1:

- **Inter Thai**. A font carries its line metrics three times; two of them are Inter's, and the third, the one Windows uses, is larger. About 150 KB.
- **Pretendard**, whose Korean is drawn to stand beside Inter. 6.7 MB. It has a Japanese edition, Pretendard JP, of 13 MB.

## Options considered

**One merged font, or one name for several.** The owner asked: "Should we create a new Rouge System font that merges Inter + Inter Thai + Pretendard?"

1. One merged file, built by us. Every app would read about 7.7 MB at its start, where Inter alone is 0.9 MB. It would be built again at each release of three projects.
2. One name for the order (chosen). Each file is meant to be read only when its script appears (the design; it is measured when it is built). The text looks the same.

**The files as released, or cut.**

1. As released. In our own apps the fallback's Latin letters are never drawn, because Inter comes first and has them. This was the coordinator's and the agent's lean.
2. Cut to what Inter lacks, and renamed (chosen).

**Japanese.**

1. Pretendard JP for Japanese.
2. Noto for Japanese, as for Chinese (chosen).

## Decision and reasons

The order is the owner's: "Ok. Let's do Inter, Inter Thai, Pretendard, and then Noto for everything else."

On the files: "Can we remove the latin characters from the thai/korean/jp variants, so that they only contain the characters we don't have in Inter? And yes, let's have Rouge System be that order of fallback." When the smaller saving and the upkeep were put to them: "No, cut the files and rename them all." No further reason was given. One effect is that an app that asks for one of these files by name can never draw our interface's Latin letters in another font than Inter.

On Japanese, the owner had first asked for Pretendard JP, and then how the choice by language works: "We might need to cut the japanese variant if this results in weird behavior." It does:

- Japanese and Chinese share characters that each draws in its own way. A text is taken as Japanese when it has kana. A text of shared characters alone, as many names, places and file names are, follows the app's language, and is taken as Chinese in an app that is in neither.
- So in a list of file names, two neighboring Japanese names could be drawn in two different fonts. With Noto for both, some characters still change shape between the two, but the font, its size and its weight stay the same.
- Pretendard JP lacks characters that Chinese needs. If it stood in the one order for everybody, a Chinese sentence would be drawn in two fonts.

The owner: "Ok. No Pretendard JP then. Go for Noto. Ship it."

## What follows from it

- The Korean file keeps Hangul only. Pretendard's own kana, full-width forms and Chinese and Japanese punctuation are cut too, so that a Japanese sentence stays in one font.
- Pretendard's name is reserved by its license, so a cut file must have another. Both cut files get names of ours. Their licenses and notices stay beside them, as with the fonts of D97.
- Apps of other toolkits get the same order when they ask the system for its interface font.

## What it costs, and what is accepted

- The files are cut again at each release of the two projects. The saving is small: 6.7 MB becomes about 6.3 MB (as built, 5.6 MB).
- About 6.5 MB more in the repository, and again at each update.
- Japanese and Chinese do not match Inter as closely as Korean and Thai do.
- The language of a text is a guess wherever an app does not say it.

## What it does not decide

- Which of Inter Thai's two forms of letters is used, with loops or without. The owner has not seen them side by side yet.
- The emoji font (T131) and the code font (D62: Fira Code).

## Links

- [D62](D062-design-language-first-choices.md), [D97](D097-the-fonts-are-committed-to-the-repository.md).
- `os/files/fonts/52-rouge-fonts.conf`: the image's font preferences.
- Tasks T251 (the choice), T371 and T373 (how an app and the image find a font for a script), T374 (weights Noto lacks).
