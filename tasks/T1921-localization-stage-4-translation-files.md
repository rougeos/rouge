---
id: T1921
title: Localization, stage 4: translation files, the tool that makes them, and a first real language
status: in-progress
owner: t1921-catalogs
area: kit
created: 2026-12-27
updated: 2026-12-27T02:44Z
parent: T165
---

## Goal

An app shows its text in a real language other than English.

Stages 1 to 3 are on main: text is written in the code so that it can be translated, a made-up long language shows what was missed, and messages, plurals, dates and numbers are formatted for every language. What is missing is the part between: the files with the translations, the tool that makes and checks them, and an app that reads them when it starts.

The owner, 2026-12-18 (T165): "I want a devX where we can just specify components directly with an enlish text, and have tooling that can generate the translation files from this, so that agents can then just fill the files with other languages."

The owner, 2026-12-27, in the chat: "By the way, how are we doing on the kit localization framework? Can the apps coordinator exercise it on the Files app to make sure everything's working as expected?" And, on the languages of the first release: "I'd like to have Chinese and Korean out of the box too."

- The design is in kit/docs/proposals/localization.md: sections 6 (the tooling and the files) and 9.2 (stage 4).
- The files' form and place, and what shows when a translation is missing or old, follow the recommendations of its section 10 until the owner says otherwise.
- Not in it: changing the language while an app runs (stage 5), a bold word or a link inside a translated sentence laid out as one line (stage 6), text written in Rust (stage 7).

## Done when

- [ ] A command gathers every text of a package and of an app from the code into one file for each language, keeps the translations that are there, and says what is missing or out of date
- [ ] A check refuses a broken translation: a value or a tag that is lost, a plural form the language needs, bad syntax. Each kind of error is seen red once
- [ ] An app starts in a language that has a file, with that language's plurals and numbers; a text without a translation shows in English
- [ ] The component library and Files are translated into one language written in Latin letters and one of Chinese or Korean, filled by an agent, and are looked at in pictures, light and dark
- [ ] The page for app authors says how a language is added, and the apps' coordinator has used it on Files

## Log

- 2026-12-27T02:42Z assigned: t1921-catalogs
- 2026-12-27T02:42Z started
- 2026-12-27T02:44Z Measured where to format (plain Node on the Mac): in JavaScript with Intl, 10,000 plural rows take 10 ms and a second language's Intl objects 0.1 ms; no native change needed in this stage.
  - Sent kit-coordinator the plan; waiting for the yes.
