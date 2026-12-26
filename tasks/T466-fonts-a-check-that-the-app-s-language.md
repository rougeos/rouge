---
id: T466
title: Fonts: a check that the app's language picks the Chinese, Japanese or Korean forms
status: done
owner: t251-fonts
area: kit
created: 2026-12-22
updated: 2026-12-23T20:09Z
---

## Goal

Nothing checks that the app's language picks the Chinese, Japanese or Korean forms of Han characters.

Since T371 the language reaches the text engine, and by reading the code a Japanese app should get the Japanese face. That is reasoning, not a check: the four page checks for these languages judge only the face's file, which is one collection for all four, and the forms check reports the case with no language.

No app can set such a language yet: the intl package has none of the three today. So this waits for the first of them, or for a test hook.

## Done when

- [x] In the image-fonts part, the language is set to Japanese, then Traditional Chinese, then Korean, and each time the same Han characters are required to match that language's forms (the ones drawn beside kana, bopomofo, Hangul). It fails first on a build that does not pass the language on.
- [x] The probe's table keeps its weight 600 column for these languages (today the log line's length cuts it).
- [x] Checked by the coordinator and on main.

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
- 2026-12-23T18:56Z With T251's font work on top (a trial in the job's own copy, gh-51411418289): the whole part passes, the three language lines too. The Korean line of the page is then drawn in our own Rouge System Korean.
  - Which file the Han characters come from after the landing was not shown by that job: it looked at the files still mapped once the app was at rest, and the renderer lets go of them by then. A second job records each font file as it is opened.
- 2026-12-23T19:03Z Which font file the Han characters come from, before T251's landing and after it: the image's `NotoSansCJK-Regular.ttc` (`NotoSansCJK-Bold.ttc` at 600).
  - Shown with T251's work on top (gh-51412604026), each font file recorded as it was opened: in every language the app opens those two and our own files (Inter, Fira Code, `RougeSystemKorean.ttf`), and no other of the image's four fonts that have these characters.
  - Our Korean file is opened only for the Hangul sign beside the Han characters. The Thai file will change nothing here.
  - For T251's landing: T466 merges cleanly with its branch, and the prepared Thai files then go in with `git apply -3` (a plain `git apply` stops at the head text of `image_fonts.py`).
  - Main is merged (b7f5ee7f6); the check runs once on x86_64 before I hand it over.
- 2026-12-23T19:06Z x86_64 as well (gh-51413954775, at b7f5ee7f6): the whole part passes, 16 lines, and the three language lines fail on a build that does not pass the language on.
  - Ready for the coordinator: kit/t466-han-forms at b7f5ee7f6, five files, all of them tests or the font probe.
- 2026-12-23T20:09Z checked: Checked by the coordinator and on main.
- 2026-12-23T20:09Z done

## Result

On main in f67e62fe9: Japanese, Traditional Chinese and Korean each draw their own forms of the same characters, checked by pictures in every run; kit run 51420238207 and desktop run 51420244117, read job by job (Linux arm64 and macOS).
