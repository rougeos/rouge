---
id: T2093
title: Text: the shapes of Chinese, Japanese and Korean letters follow the person's list of languages
status: done
owner: kit-coordinator
area: kit
created: 2026-12-27
updated: 2026-12-27T23:33Z
parent: T172
---

## Goal

The same character is drawn differently in Chinese, Japanese and Korean. Which one a person expects depends on the languages they read, also when the interface is in English.

The base keeps a list of languages for each person and hands it to every program as `PANGO_LANGUAGE`, from most to least wanted (agreed with the base's team, T172). Our text engine takes the language for the shapes from there first, and from the interface's language when it is not set.

It has to be on main before the image has the setting.

## Done when

- [x] With an English desktop and Japanese further down the list, Chinese characters in a file name are drawn in their Japanese shapes; with Simplified Chinese instead, in the Chinese ones
- [x] The words of the interface still follow the person's language alone
- [x] The page about languages says which setting is read for what

## Log

- 2026-12-27T15:33Z The engine asks the person's list first, and the words' languages when there is no list. The words never follow it. Tests for both, red without the change.
  - It is in the desktop's next version, whose runs are repeated now. Still to see: a file name drawn in its Japanese shapes with the image's own setting.
- 2026-12-27T15:33Z started
- 2026-12-27T16:40Z checked: The words of the interface still follow the person's language alone
- 2026-12-27T16:40Z checked: The page about languages says which setting is read for what
- 2026-12-27T16:40Z On main with the forty-second version (c8de522f3).
  - Left: a file name seen in its Japanese shapes on the image, with the image's own setting.
- 2026-12-27T16:40Z blocked: An image with the forty-second version: a file name in its Japanese shapes is looked at there.
- 2026-12-27T21:45Z blocked: On the image: it becomes a line in the test of a person's own languages (T2213).
- 2026-12-27T23:33Z checked: With an English desktop and Japanese further down the list, Chinese characters in a file name are drawn in their Japanese shapes; with Simplified Chinese instead, in the Chinese ones
- 2026-12-27T23:33Z done

## Result

On the image, in an English session, the characters of a file's name are drawn in their Japanese shapes with Japanese next on the person's list, and in the Chinese ones with Simplified Chinese there; each is the same as with that language alone.

Looked at by the coordinator, enlarged. It is a line of the base's image tests from now on (G25, with its sixteenth), seen red with the setting taken away.
