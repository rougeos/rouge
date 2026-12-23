---
id: T466
title: Fonts: a check that the app's language picks the Chinese, Japanese or Korean forms
status: queued
owner: coordinator
area: kit
created: 2026-12-22
updated: 2026-12-22T10:02Z
---

## Goal

Nothing checks that the app's language picks the Chinese, Japanese or Korean forms of Han characters.

Since T371 the language reaches the text engine, and by reading the code a Japanese app should get the Japanese face. That is reasoning, not a check: the four page checks for these languages judge only the face's file, which is one collection for all four, and the forms check reports the case with no language.

No app can set such a language yet: the intl package has none of the three today. So this waits for the first of them, or for a test hook.

## Done when

- [ ] In the image-fonts part, the language is set to Japanese, then Traditional Chinese, then Korean, and each time the same Han characters are required to match that language's forms (the ones drawn beside kana, bopomofo, Hangul). It fails first on a build that does not pass the language on.
- [ ] The probe's table keeps its weight 600 column for these languages (today the log line's length cuts it).
- [ ] Checked by the coordinator and on main.
