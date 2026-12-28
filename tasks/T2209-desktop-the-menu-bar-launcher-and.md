---
id: T2209
title: Desktop: the menu bar, launcher and notifications in the person's language
status: done
owner: t2209-desktop-languages
area: kit
created: 2026-12-27
updated: 2026-12-28T01:02Z
parent: T165
---

## Goal

The first release has eight languages (D262). Files and the component library have theirs begun; the desktop itself speaks English only: `kit/apps/shell*` have no catalogs.

This is stage 4 of `kit/docs/proposals/localization.md` for the desktop's own pieces.

## Done when

- [x] The menu bar, its menus, the Control Center, the notifications, the launcher and the locked screen's words come from catalogs, each text written localized in place
- [x] Drafts for the seven languages beside English, each marked as a draft until a person who speaks it has read it
- [x] The desktop starts in the person's language and shows dates, times and counts its way; seen in pictures in German, Korean and Simplified Chinese with nothing cut or overlapping
- [x] A check fails when a text of the desktop has no entry in a catalog

## Log

- 2026-12-27T21:44Z assigned: t2209-desktop-languages
- 2026-12-27T21:44Z started
- 2026-12-27T21:45Z Read the desktop's code. 112 texts in four packages, almost all already written for translation; the compositor draws no words.
  - To repair: one label joined from pieces, and dates and times that ignore the region.
  - The compositor does not hand PANGO_LANGUAGE to the desktop's program.
  - Plan sent to kit-coordinator; waiting for the answer.
- 2026-12-27T21:46Z Read the desktop's code. 112 texts in four packages, almost all already written for translation; the compositor draws no words.
  - To repair: one label joined from pieces, and dates and times that ignore the region.
  - The compositor does not hand PANGO_LANGUAGE to the desktop's program.
  - Plan sent to kit-coordinator; waiting for the answer.
- 2026-12-27T21:51Z Branch kit/t2209-desktop-languages.
  - 9eb9ae547 (code): dates and times by language and region, one joined label made a message, PANGO_LANGUAGE passed to the desktop's program. Hosted job gh-52176597844.
  - e5e9e77c9 (languages): drafts in the seven languages for the desktop (94 texts) and the library (60), guesses marked 'unsure', and a check in npm test that fails on a missing text. Hosted job gh-52176876743 with the pictures.
- 2026-12-27T22:44Z Both hand-ins are ready on kit/t2209-desktop-languages, head df6effb32. Not landed.
  - After the pictures: a tile's words and a notice's title take two lines where a language needs them.
  - Hosted jobs passed: gh-52178980838 (tests, types, behaviour; pictures in eight languages), gh-52180863077 (the head), gh-52182262845 (the built desktop started as a German session prints German words, dates and times).
  - Not checked: a real account's language on the image (T172), no native reader, screen readers, and the workflow 'kit' itself.
- 2026-12-27T22:44Z checked: Drafts for the seven languages beside English, each marked as a draft until a person who speaks it has read it
- 2026-12-27T22:44Z checked: A check fails when a text of the desktop has no entry in a catalog
- 2026-12-27T22:50Z Read and looked at by the coordinator (German, French, Korean) and accepted for the next landing. Before it: the web view's five missing languages. The Korean line break is T2236.
- 2026-12-28T00:23Z Hand-in for the forty-seventh: kit/t2209-desktop-languages, head 52afe3d65. Not landed.
  - The forty-sixth merged; the web view's texts have the five missing languages; the missing-text check covers every framework package, and was seen to fail on those texts first.
  - Hosted job gh-52193321902 passed: 2763 tests, 0 failed, types, dark pictures in German and Simplified Chinese; the ones looked at show nothing cut by the product.
  - An earlier try, gh-52188057631, was stopped at the 45-minute limit with no output from any step after the build; cause not known.
- 2026-12-28T01:02Z checked: The menu bar, its menus, the Control Center, the notifications, the launcher and the locked screen's words come from catalogs, each text written localized in place
- 2026-12-28T01:02Z checked: The desktop starts in the person's language and shows dates, times and counts its way; seen in pictures in German, Korean and Simplified Chinese with nothing cut or overlapping
- 2026-12-28T01:02Z done

## Result

On main with 1df86d3c0. The menu bar and its menus, the Control Center, the notifications, the launcher and the locked screen's words come from catalogs, in the first release's eight languages; dates and times follow the person's region.
Seen in pictures in German, Korean and Simplified Chinese, light and dark, with nothing cut or overlapping. A check fails when a text has no entry.
The translations are drafts: no native speaker has read them. Not tried: an account's language on an image, a screen reader. That Korean lines break inside a word is T2236. The whole run 52196525433 was read job by job on both processor types and macOS, with none red; the desktop's own run 52194160182 too.
