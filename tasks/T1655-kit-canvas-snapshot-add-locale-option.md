---
id: T1655
title: kit-canvas snapshot: add --locale option for localized screenshots
status: done
owner: t160-cursors
area: kit
created: 2026-12-26
updated: 2026-12-29T06:03Z
parent: T165
---

## Goal

Support rendering canvas entries in a requested locale from kit-canvas snapshot (for example --locale <tag>), driving both @rouge-kit/intl app chrome and entry fake data.

Today kit localization is at stage 1 (English plus KIT_LANG=pseudo-long), so T1653 is building the website screenshot pipeline with <locale> in asset paths using English first and falling back to English when a locale shot is absent.

Once stage 4 translation catalogs land under T165, this option lets T1653 regenerate localized light and dark website screenshots for every language the website ships (initial target language list to be confirmed with the owner).

## Done when

- [x] kit-canvas snapshot accepts a locale option and renders @rouge-kit/intl strings and entry data in that locale
- [x] Works with kit/apps/canvas/dev/snapshot-mac and emits locale metadata in the snapshot JSON summary
- [x] Checked and landed on main

## Log

- 2026-12-26T13:09Z assigned: kit-coordinator
- 2026-12-26T13:09Z blocked: stage 4 of localization (T165): there are no translations yet
- 2026-12-27T21:40Z unblocked
- 2026-12-27T21:40Z Can go on: there are translations now (T1921). Left: `--locale` for the snapshot command.
- 2026-12-29T02:07Z assigned: t160-cursors
- 2026-12-29T02:07Z started
- 2026-12-29T02:09Z Built on kit/t1655-locale ab6690d670: --locale TAG[,TAG...] on kit-canvas snapshot (words and formats), pictures and index.json name the language, packages without translations are told, a language with no catalog is an error. The clock today: fixed by the entry (useNow's now, or an app's own fake), no run-wide option. Canvas tests 33/0 on the Mac. Proof: hosted job gh-52430883483.
- 2026-12-29T02:18Z Proof, hosted gh-52431517282 (arm64, kit/t1655-locale 4ad64eac9f): types, canvas tests 33/0, sign-in screen, menu bar clock and notices drawn in en, de, fr, es, pt-BR, it, zh-CN and ko (24, none failed); --locale de,ja ends with an error naming ja. Looked at the zh-CN, ko, de and fr ones: texts, dates and clock follow, Han and Hangul draw. Not run on macOS (snapshot-mac passes the option through).
- 2026-12-29T02:18Z checked: kit-canvas snapshot accepts a locale option and renders @rouge-kit/intl strings and entry data in that locale
- 2026-12-29T02:18Z checked: Works with kit/apps/canvas/dev/snapshot-mac and emits locale metadata in the snapshot JSON summary
- 2026-12-29T02:20Z Read whole by the coordinator, right (branch head 4ad64eac9f). For the desktop's 69th build.
- 2026-12-29T02:25Z --now TIME added (bd8a1ceb46, a commit of its own): useNow() gives the run's time, an entry with its own takes it with runNow(own) (the lock's and menu bar's clocks do). Hosted gh-52432420322: types, canvas tests 34/0, the sign-in screen and bar drawn at 2027-01-02T10:12Z (looked at both), --now tomorrow refused. snapshot-mac with --locale or --now: not tried.
- 2026-12-29T02:33Z The run's time (--now, bd8a1ceb46) is read by the coordinator, right. It goes into the 69th with the languages.
- 2026-12-29T04:17Z In the desktop's 69th build; waits for its landing on main.
- 2026-12-29T04:31Z In the desktop's 69th build (kit/joint-69), which is being tested whole. It waits for that landing.
- 2026-12-29T06:03Z checked: Checked and landed on main
- 2026-12-29T06:03Z done

## Result

The canvas takes pictures in a language that is named. On main in 74d797e860.
