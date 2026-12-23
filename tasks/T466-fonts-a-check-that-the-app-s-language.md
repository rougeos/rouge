---
id: T466
title: Fonts: a check that the app's language picks the Chinese, Japanese or Korean forms
status: in-progress
owner: t251-fonts
area: kit
created: 2026-12-22
updated: 2026-12-23T18:54Z
---

## Goal

Nothing checks that the app's language picks the Chinese, Japanese or Korean forms of Han characters.

Since T371 the language reaches the text engine, and by reading the code a Japanese app should get the Japanese face. That is reasoning, not a check: the four page checks for these languages judge only the face's file, which is one collection for all four, and the forms check reports the case with no language.

No app can set such a language yet: the intl package has none of the three today. So this waits for the first of them, or for a test hook.

## Done when

- [x] In the image-fonts part, the language is set to Japanese, then Traditional Chinese, then Korean, and each time the same Han characters are required to match that language's forms (the ones drawn beside kana, bopomofo, Hangul). It fails first on a build that does not pass the language on.
- [x] The probe's table keeps its weight 600 column for these languages (today the log line's length cuts it).
- [ ] Checked by the coordinator and on main.

## Log

- 2026-12-23T18:43Z assigned: t251-fonts
- 2026-12-23T18:45Z started: On kit/t466-han-forms, from main. First whether the three characters of today's forms line (直骨角) are drawn differently in all of Japanese, Traditional Chinese and Korean, read from the image's own font.
- 2026-12-23T18:49Z The three characters of the probe's forms line could not serve: 直骨角 has the same glyphs in Japanese and Korean, read from the image's own Noto Sans CJK (gh-51410416247). They are now 次誤述, each with four glyphs of its own: Japanese, Korean, Simplified and Traditional Chinese.
  - The check is written on kit/t466-han-forms: the probe's app starts in Japanese, Traditional Chinese and Korean, and Han characters alone must be the same pixels as beside kana, bopomofo or Hangul, and unlike the other two. A build that does not pass the language on is tried beside it.
- 2026-12-23T18:54Z The check passes, and fails where it must (gh-51411319249, arm64, on the image's own fonts, 69e3334ab).
  - As written: `image-fonts.language.ja`, `.zh-Hant` and `.ko` pass, each drawn in its own language's forms and unlike the other two. The part takes 15 s.
  - On a build that does not pass the language on (the request to the text engine taken out): all three fail, drawn in none of the three.
  - The first job had the old characters, alike in Japanese and Korean, and the check failed those two: it does not pass on a tie.
  - The probe's table keeps its column at 600: the font is named once a line. Noto Sans CJK is Bold there, Regular at 400 and 500.
- 2026-12-23T18:54Z checked: In the image-fonts part, the language is set to Japanese, then Traditional Chinese, then Korean, and each time the same Han characters are required to match that language's forms (the ones drawn beside kana, bopomofo, Hangul). It fails first on a build that does not pass the language on.
- 2026-12-23T18:54Z checked: The probe's table keeps its weight 600 column for these languages (today the log line's length cuts it).
