---
id: T1921
title: Localization, stage 4: translation files, the tool that makes them, and a first real language
status: done
owner: t1921-catalogs
area: kit
created: 2026-12-27
updated: 2026-12-27T05:42Z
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

- [x] A command gathers every text of a package and of an app from the code into one file for each language, keeps the translations that are there, and says what is missing or out of date
- [x] A check refuses a broken translation: a value or a tag that is lost, a plural form the language needs, bad syntax. Each kind of error is seen red once
- [x] An app starts in a language that has a file, with that language's plurals and numbers; a text without a translation shows in English
- [x] The component library and Files are translated into one language written in Latin letters and one of Chinese or Korean, filled by an agent, and are looked at in pictures, light and dark
- [x] The page for app authors says how a language is added, and the apps' coordinator has used it on Files

## Log

- 2026-12-27T02:42Z assigned: t1921-catalogs
- 2026-12-27T02:42Z started
- 2026-12-27T02:44Z Measured where to format (plain Node on the Mac): in JavaScript with Intl, 10,000 plural rows take 10 ms and a second language's Intl objects 0.1 ms; no native change needed in this stage.
  - Sent kit-coordinator the plan; waiting for the yes.
- 2026-12-27T02:56Z Branch kit/t1921-catalogs, head aedd1397e: tool, build, runtime, German and Korean drafts, docs. Local Node tests pass (intl 60, catalogs 7); 16 faults put back were each seen red.
  - Hosted job gh-52047332435 is running: typecheck, npm test, the built-app fault, the launcher bundle, start times and pictures.
- 2026-12-27T03:02Z First hosted job gh-52047332435 at aedd1397e: typecheck clean, intl check --all 163 ms, built-app fault seen red, launcher holds 16 files of ours only, pseudo entries PASS (library 117, tasks 21).
  - Red: one cli test (the order of the declaration's field list, fixed in 2268102ed), no pictures and no start times (the job's own ordering). Second job gh-52047975660 is running.
- 2026-12-27T03:08Z Head 2268102ed. Second hosted job gh-52047975660: cli tests 98 of 98, 236 pictures each in German and Korean; its start-time step was red (the job gave Files no data folder of its own).
  - Third job gh-52048377695, Files to first frame on a hosted arm64 runner, median of 15 starts: main 123 ms, branch in English 124 ms, branch with KIT_LANG=de 124 ms.
  - Looked at Files and a sample of library entries, German and Korean, light and dark: no translated text seen cut off or overflowing.
  - About half of the translated texts (menus, key names, progress and error messages) are drawn by no entry, so no picture covers them.
- 2026-12-27T03:08Z checked: A command gathers every text of a package and of an app from the code into one file for each language, keeps the translations that are there, and says what is missing or out of date
- 2026-12-27T03:08Z checked: A check refuses a broken translation: a value or a tag that is lost, a plural form the language needs, bad syntax. Each kind of error is seen red once
- 2026-12-27T03:08Z checked: An app starts in a language that has a file, with that language's plurals and numbers; a text without a translation shows in English
- 2026-12-27T03:08Z checked: The component library and Files are translated into one language written in Latin letters and one of Chinese or Korean, filled by an agent, and are looked at in pictures, light and dark
- 2026-12-27T03:08Z apps-coordinator followed making-an-app.md on a clean Files export (add, todo, fill, extract, check, de and ko): 23 entries kept in each, catalogs byte-identical to the drafts (its message to kit-coordinator).
- 2026-12-27T03:08Z checked: The page for app authors says how a language is added, and the apps' coordinator has used it on Files
- 2026-12-27T03:16Z As kit-coordinator asked: 9d40b77dd gives a folder piece KIT_LANG (compositor's passed list, README, one new B6 check).
  - Hosted job gh-52048799821: step pieces_review, pixman, green as committed; with the line taken out only the new check fails.
- 2026-12-27T03:38Z Merged main after the thirty-sixth landing (230d0bb33, no conflicts) and checked it again on hosted arm64.
  - gh-52050955185: typecheck, npm test, intl check, launcher and pseudo entries green; 238 pictures each in German and Korean.
  - gh-52050962211: pieces_review on pixman and gles, clippy and 463 unit tests green.
- 2026-12-27T04:57Z Fault of mine found in the thirty-seventh's run: setLanguage with a tag that has no translations fell back to English, and the text engine was told English.
  - Fixed on kit/t1921-text-language (7b79e1596): the engine gets the app's Japanese, Chinese or Korean, else the person's, else the app's language.
  - Hosted x86_64 job gh-52059008815: typecheck, npm test and the image-fonts part green, the three language checks PASS.
- 2026-12-27T05:05Z The whole run of the thirty-seventh found one fault of this piece: an app that has no Japanese, Chinese or Korean texts told the text engine it was in English, and Han characters lost the forms the person reads.
  - Repaired: the text engine is told the person's own Japanese, Chinese or Korean in such an app. The three checks that were red pass on x86_64, and the second whole run is under way.
- 2026-12-27T05:42Z done

## Result

On main with the thirty-seventh build (9ece74624, 67e6c0310).

A package's texts are gathered into one file for each language, checked, and built into the app. German and Korean drafts exist for the library and Files.

- Not in yet: changing the language while an app runs, sentences with links or bold, texts written in Rust, the desktop's own pieces.
- The drafts have not been read by a native reader.
- Files uses it in T1924. The languages of the first release are T1923, with the owner.
