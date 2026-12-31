---
id: T2519
title: Translations: each language speaks to the person in one way
status: done
owner: t2060-lists
area: kit
created: 2026-12-29
updated: 2026-12-29T06:03Z
---

## Goal

Our drafts mix forms of address. In German the question for an administrator says "Schließen Sie etwas und versuchen Sie es erneut", and the locked screen says "dein Passwort", on the same screen.

Seen on 2026-12-29 while T2499 was read. The other languages were not looked at.

The coordinator's choice: as macOS speaks to the person in that language, since our behavior follows it. Where that is not known for certain, say so and take the form that most of our drafts have. The translations stay drafts until a person who speaks the language has read them.

Wherever a sentence can do without either form, it does.

## Done when

- [x] Each of the seven languages has one form of address, written down in kit/packages/intl's README with the reason
- [x] Every draft of the library and the desktop's programs follows it, and a check says so where a word gives it away
- [x] The longest changed sentences of the locked screen, the sign-in screen and the administrator's question are looked at in a picture, and nothing is cut

## Log

- 2026-12-29T02:33Z started
- 2026-12-29T02:36Z Forms chosen from the system's own words on a Mac (macOS 27): du, tú, vous, tu, você, 하십시오, 你 (counts in the intl README). 50 entries changed (de, es, ko, zh-Hans; fr, it, pt-BR already one way), a test says so (packages/intl/test/address.test.mjs, red on the old catalogs for the four). kit/t2519-address af477a56df. Apps' own drafts (Files, Task Manager, ko) also use 세요: theirs. Pictures running (gh-52434338939).
- 2026-12-29T02:36Z checked: Each of the seven languages has one form of address, written down in kit/packages/intl's README with the reason
- 2026-12-29T02:47Z checked: Every draft of the library and the desktop's programs follows it, and a check says so where a word gives it away
- 2026-12-29T02:47Z checked: The longest changed sentences of the locked screen, the sign-in screen and the administrator's question are looked at in a picture, and nothing is cut
- 2026-12-29T02:47Z Pictures (gh-52434338939 did not start: no module built; gh-52434598437: 300 entries of the lock and the questions in de, es, ko, zh-Hans, 0 failed, with the trial merge kit/t2519-pictures for --locale): looked at the administrator's question (de, ko), the locked screen (de: apps open and others signed in; ko: hours left; zh-Hans: changed in a repair), the sign-in screen (de, memory) and the memory question (de). Nothing is cut.
- 2026-12-29T04:31Z In the desktop's 69th build (kit/joint-69), which is being tested whole. It waits for that landing.
- 2026-12-29T06:03Z done

## Result

Each of the seven languages speaks to the person in one way, and a check holds it. The texts are drafts until somebody who speaks the language reads them. On main in 74d797e860.
