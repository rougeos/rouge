---
id: T172
title: Localization, the base system's part (D95, D154)
status: queued
owner: os coordinator
area: os
created: 2026-12-18
updated: 2026-12-27T02:43Z
---

## Goal

The base system's part of localization (D95: it ships with the first release; D154; the framework's plan is kit/docs/proposals/localization.md, section 9.3).

The OS owes:
- the user's languages and region in the session's environment (LANGUAGE, LANG, LC_*) from a setting kept in the user's folder, with one written mapping between the framework's formats and glibc's variables;
- a machine language for the screens before sign-in, kept in the machine area;
- text before the desktop exists (disk unlock, update progress, the emergency screen), possibly drawn to pictures when the image is built;
- our services sending a message id with values and never English prose;
- the extraction check for os/ in the OS workflow;
- and what ships of glibc's locales and of the framework's formatting data once the language list is known (Q153, the owner's).

## Done when

- [ ] The session's environment carries the user's languages and region, with a test
- [ ] A machine language setting that the screens before sign-in read
- [ ] Early-boot text in the machine's language, with the way it is drawn chosen and measured (initrd size)
- [ ] Our services' user-facing messages are ids with values; the extraction check runs in the OS lint job
- [ ] Locale data in the image settled with the kit coordinator and the language list (Q153)

## Log

- 2026-12-27T02:43Z Chinese and Korean come with the first release, without a download, as relayed by Kit from the owner on 2026-12-27. The full list is asked in T1923, and Kit writes the record (Q153).
  - What it means here once it is answered: the fonts for Chinese, Japanese and Korean, today only in the test image, go into the images for people; the locales of the list; and an engine for typing each language.
  - The engines are Kit's page (T1922): it says what each needs from the base. This task starts after both.
